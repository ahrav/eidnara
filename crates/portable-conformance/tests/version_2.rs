//! Version 2's cases, `fixtures-version-2`, on the scripted provider that serves both versions: they pass there
//! beside the release's own, and each fails on that provider with one planted fault, at the step that holds the rule
//! the fault breaks. A fault keeps the word of the answer it stands behind wherever it can, so that what fails the case
//! is what the binding then reaches.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use portable_conformance::{
    Case, CaseResult, Memory, NO_BINDING, Needed, Opened, Provider, ProviderError,
    ScriptedProvider, Sent, Statement, StoreState, Stored, UNWRITTEN_KEY, fixtures_dir,
    fixtures_version_2_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, EndAnswer, EndBody, EndOutcome, EndRequest,
    FindAnswer, FindBody, FindRequest, Freshness, Operation, ReachAnswer, ReachBody, ReachOutcome,
    ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Map, Value, json};

/// The first Find of `four-workspaces` ranks four workspaces at once: it names a memory of each, and the judge takes each
/// under the alias that reaches it alone.
#[test]
fn version_2s_cases_pass_beside_the_release_whose_results_stand_as_on_the_provider_of_version_1() {
    let mut cases = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    assert_eq!(cases.len(), 22);
    cases.extend(load_cases(&fixtures_dir()).expect("the release's cases load"));
    let both = run(&mut ScriptedProvider::both_versions(), &cases, "both");
    for case in &both.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert!(both.passed, "{both:?}");
    let release = run(&mut ScriptedProvider::new(), &cases[22..], "one");
    assert_eq!(both.cases[22..], release.cases);
}

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Find or a Read is answered as if the members the contract does not define were left out.
    PassesOverMembersOfAFind,
    PassesOverMembersOfARead,
    /// The entries ahead of the one at fault are mapped by the refused `reach` of this number.
    MapsAheadOfRefusal(usize),
    /// The refused `reach` of this number spends the binding's one.
    SpendsItsReachOnRefusal(usize),
    /// Each maps its entries though it answers `denied`: a second `reach`, one under another gateway's handle, one
    /// ahead of Bind, one on a binding whose Bind listed no `reach`, and one that names an alias Bind did not list.
    MapsASecondReach,
    MapsUnderAnotherHandle,
    MapsAheadOfBind,
    MapsWithoutTheWord,
    MapsListedEntriesAlone,
    MapsOnVersion1,
    /// A `reach` refused behind the loss of the store maps its entries and spends nothing.
    MapsBehindTheLoss,
    /// A `reach` that the binding does not allow is refused with Bind's word where a workspace of an entry that Bind
    /// listed, or the daemon, fails, ahead of `denied`.
    ResolvesAheadOfDenied,
    TellsAnUnwrittenKey,
    /// A Read of a source the binding reaches answers `changed` for a key no record stands under.
    ChangesAnUnwrittenKey,
    /// A Read finds its key in the memory of each source the binding reaches.
    ReadsAcrossSources,
    /// A retirement leaves its record in the memory, where a Find returns it.
    FindsARetiredRecord,
    /// A rejected approach is kept as a decision, which never expires.
    KeepsAnExpiredMemory,
    /// A Read behind a correction answers the head's content, whatever revision it sent.
    ReadsTheHeadAtAnyRevision,
    /// A Find reports a source that the binding does not allow `complete`.
    SearchesADeniedSource,
    /// The limit is filled source by source, in the order of the Find's sources, before the results are ranked.
    FillsTheLimitBySource,
    KeepsOneResultOfEachSource,
    /// Bind's `operations` close nothing, or no Find.
    AllowsEveryOperation,
    AllowsEveryFind,
    /// A Find under another gateway's handle is answered as one under its own.
    FindsUnderAnyHandle,
    /// A Bind answer of version 2 lists `north` beside `memory`.
    ListsAnAlias,
    /// One of version 2 lists `host_records` without candidates, or with Read.
    ListsHostRecordsWithoutCandidates,
    ListsHostRecordsForRead,
    /// A Find or a Read with a member that names a workspace of the case by its id is answered as if it had none.
    ServesAMemberThatNamesAWorkspace,
    /// A Read answers `missing` for what it finds.
    LosesContent,
    PassesOverTheScanBound,
    /// A refusal for the version lists version 1 alone, or version 2 alone, or each time one version fewer.
    HidesVersion2,
    HidesVersion1,
    ChangesItsList,
    ListsNoReadOnVersion2,
    ServesVersion1Alone,
    /// A Bind answer of version 1 lists candidates for `memory`, which the provider takes on no version.
    ListsCandidatesOnVersion1,
    NamesTheFirstSource,
    /// Each source searched reports what the first of them does.
    ReportsOneCoverage,
    /// An entry's directory maps it with no statement, or never maps it.
    TakesADirectoryForAStatement,
    PassesOverTheStatement,
    NamesAnotherRevision,
    /// The store answers on behind its loss.
    PassesOverTheLoss,
    /// An `end` that answers `ended` ends nothing.
    EndsNothing,
    /// An ended alias is left out of each answer once it has taken its places in the cut.
    KeepsItsPlaces,
    /// A `reach` that names an ended alias maps it, though it answers `denied`.
    MapsAnEndedAlias,
    /// The `denied` answer to an `end` of this number ends the gateway's binding.
    EndsThoughDenied(usize),
    /// The `ended` answer of this number says `denied`.
    DeniesAnEnd(usize),
    /// An `end` on one gateway ends the same on each other.
    EndsOnEveryGateway,
    /// A gateway whose binding an `end` has ended takes another Bind.
    BindsBehindAnEnd,
    /// A Find or a Read that is refused for a member `end` ends the alias that the member names.
    EndsByAMemberOfAFind,
    EndsByAMemberOfARead,
    /// The fault returns `missing` for a matching `correct` or `retire` whose key starts with `UNWRITTEN_KEY` or is absent
    /// from `self.stored`. The first flag selects whether the key has that prefix, the second whether an earlier `write`
    /// had the same `write_id`.
    TellsAKeyOfAWrite(&'static str, bool, bool),
    /// The `write` of this number answers `denied` and takes effect in the workspace that the case's memories stand in.
    AppliesADeniedWrite(usize),
    /// A Read answers, at the pair that stands, the text of a `correct` of its key that was denied: a text written in
    /// place, which no Find shows, since none holds a rationale.
    ServesTheTextOfADeniedCorrect,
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
            Fault::SpendsItsReachOnRefusal(1),
            "reach-refused-sets-nothing",
            14,
        ),
        (
            Fault::SpendsItsReachOnRefusal(4),
            "reach-refused-sets-nothing",
            23,
        ),
        (Fault::MapsBehindTheLoss, "reach-refused-sets-nothing", 24),
        (Fault::MapsASecondReach, "reach-once", 8),
        (Fault::MapsAheadOfBind, "reach-denied", 6),
        (Fault::MapsUnderAnotherHandle, "reach-denied", 9),
        (Fault::MapsWithoutTheWord, "reach-denied", 13),
        (Fault::MapsListedEntriesAlone, "reach-denied", 15),
        (Fault::TellsAnUnwrittenKey, "sources-not-reached", 15),
        (Fault::ReadsAcrossSources, "sources-not-reached", 23),
        (Fault::FindsUnderAnyHandle, "sources-not-reached", 29),
        (Fault::FindsARetiredRecord, "records-of-an-alias", 9),
        (Fault::KeepsAnExpiredMemory, "records-of-an-alias", 9),
        (Fault::ReadsTheHeadAtAnyRevision, "records-of-an-alias", 10),
        (Fault::NamesTheFirstSource, "four-workspaces", 13),
        (Fault::KeepsOneResultOfEachSource, "four-workspaces", 13),
        (Fault::FillsTheLimitBySource, "four-workspaces", 14),
        (Fault::AllowsEveryOperation, "four-workspaces", 16),
        (Fault::AllowsEveryFind, "four-workspaces", 20),
        (Fault::ListsAnAlias, "reach-once", 5),
        (Fault::ListsHostRecordsWithoutCandidates, "reach-once", 5),
        (Fault::ListsHostRecordsForRead, "reach-once", 5),
        (
            Fault::ServesAMemberThatNamesAWorkspace,
            "members-name-no-workspace",
            7,
        ),
        (Fault::ReportsOneCoverage, "coverage-of-each-source", 8),
        (Fault::ResolvesAheadOfDenied, "coverage-of-each-source", 13),
        (Fault::MapsOnVersion1, "version-1-binding", 6),
        (Fault::PassesOverTheStatement, "existing-project", 7),
        (Fault::MapsAheadOfRefusal(1), "existing-project", 8),
        (Fault::TakesADirectoryForAStatement, "existing-project", 10),
        (Fault::ResolvesAheadOfDenied, "existing-project", 15),
        (Fault::EndsThoughDenied(1), "end-of-an-alias", 15),
        (Fault::EndsNothing, "end-of-an-alias", 18),
        (Fault::KeepsItsPlaces, "end-of-an-alias", 18),
        (Fault::TellsAnUnwrittenKey, "end-of-an-alias", 20),
        (Fault::DeniesAnEnd(2), "end-of-an-alias", 31),
        (Fault::DeniesAnEnd(3), "end-of-an-alias", 32),
        (Fault::EndsOnEveryGateway, "end-of-an-alias", 34),
        (Fault::DeniesAnEnd(4), "end-of-an-alias", 36),
        (Fault::DeniesAnEnd(1), "end-ahead-of-a-reach", 6),
        (Fault::MapsAnEndedAlias, "end-ahead-of-a-reach", 8),
        (Fault::EndsNothing, "end-of-a-binding", 11),
        (Fault::BindsBehindAnEnd, "end-of-a-binding", 18),
        (Fault::EndsOnEveryGateway, "end-of-a-binding", 20),
        (Fault::PassesOverMembersOfAFind, "end-denied", 17),
        (Fault::PassesOverMembersOfARead, "end-denied", 18),
        (Fault::EndsThoughDenied(5), "end-denied", 19),
        (Fault::EndsByAMemberOfAFind, "end-denied", 20),
        (Fault::EndsByAMemberOfARead, "end-denied", 20),
        (Fault::EndsThoughDenied(2), "end-denied", 21),
        (Fault::EndsThoughDenied(3), "end-denied", 21),
        (Fault::EndsThoughDenied(4), "end-denied", 22),
    ];
    // Of each case of a `write`, the step of the one with an unwritten key and the step of the Find behind them all, which
    // sees each of the first three applied: a `put`, a `correct` and a `retire`, of an alias the `retire` first. The Read
    // behind that Find alone sees a text that was written in place.
    let writes = [
        ("write-not-listed", 13, 14),
        ("write-on-version-1", 13, 14),
        ("write-of-host-records", 13, 14),
        ("write-of-an-alias", 15, 16),
        ("write-of-memory-not-listed", 14, 15),
        ("write-behind-an-end", 15, 16),
        ("write-before-bind", 11, 13),
        ("write-under-another-handle", 14, 15),
    ];
    let writes = writes.into_iter().flat_map(|(file, last, behind)| {
        let applies = [1, 2, 3].map(|n| (Fault::AppliesADeniedWrite(n), file, behind));
        let tells = [
            ("correct", false, false, last - 4),
            ("retire", false, false, last - 3),
            ("correct", true, false, last - 2),
            ("retire", true, false, last - 1),
            ("retire", true, true, last),
        ]
        .map(|(form, is_unwritten, is_reused, step)| {
            let fault = Fault::TellsAKeyOfAWrite(form, is_unwritten, is_reused);
            (fault, file, step)
        });
        applies.into_iter().chain(tells).chain([(
            Fault::ServesTheTextOfADeniedCorrect,
            file,
            behind + 1,
        )])
    });
    let mut files: BTreeSet<PathBuf> = (std::fs::read_dir(fixtures_version_2_dir()).unwrap())
        .map(|entry| entry.unwrap().path())
        .collect();
    for (fault, file, step) in rows.into_iter().chain(writes) {
        let result = one_result(&mut Faulty::new(Some(fault)), file);
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?} at step {step}: {result:?}"
        );
        files.remove(&fixtures_version_2_dir().join(file).with_extension("json"));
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

/// The first `end` of a case, which is to be denied, is answered wrong by one thing each time, as a `reach` is above.
#[test]
fn a_wrong_answer_to_an_end_fails_its_case_at_that_step() {
    let said = |outcome| EndBody::Answered { outcome };
    let refusal = Refusal::MalformedRequest;
    let word = "expected the `end`";
    for (body, words) in [
        (said(EndOutcome::Ended), word),
        (EndBody::Refused { refusal }, word),
        (said(EndOutcome::Unrecognized), "never sends"),
        (said(EndOutcome::Denied), "request id"),
    ] {
        let mut provider = Faulty::new(None);
        // The case's first request is a Bind, whose id a row plants.
        provider.planted_end = Some((words != "request id", body));
        let result = one_result(&mut provider, "end-of-an-alias");
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(14), reason } if reason.contains(words)),
            "{words}: {result:?}"
        );
    }
    // The build binds version 1 of the two that the Bind offers, and a binding of version 1 allows no `end`.
    let mut provider = Faulty::new(Some(Fault::ServesVersion1Alone));
    provider.planted_end = Some((true, said(EndOutcome::Ended)));
    let steps = json!([{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1, 2],
            "sources": ["memory"], "operations": ["end"], "expect": {"bound": {}}}},
        {"end": {"gateway": "g", "expect": "ended"}}]);
    let case = serde_json::from_value(json!({"name": "t", "steps": steps})).expect("it decodes");
    let result = run(&mut provider, &[case], "t").cases.remove(0).result;
    let words = "its binding does not allow";
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
        "{result:?}"
    );
    // The refusal ahead of it lists version 1 alone, so no build answers the `end` behind it `denied`.
    let mut provider = Faulty::new(Some(Fault::ServesVersion1Alone));
    provider.planted_end = Some((true, said(EndOutcome::Denied)));
    fails_behind_a_list_of_version_1(
        provider,
        json!({"end": {"gateway": "g", "expect": "denied"}}),
    );
}

/// The call's `denied` stands behind a refusal that lists version 1 alone.
fn fails_behind_a_list_of_version_1(mut provider: Faulty, call: Value) {
    let steps = json!([{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [9],
            "sources": ["memory"], "operations": ["find"], "expect": {"refused": "unsupported_version"}}},
        call]);
    let case = serde_json::from_value(json!({"name": "t", "steps": steps})).expect("it decodes");
    let result = run(&mut provider, &[case], "t").cases.remove(0).result;
    let words = "version 2 both served and not served";
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
        "{result:?}"
    );
}

/// The first `write` of a case, which is to be denied, is answered wrong by one thing each time, as a `reach` is above.
#[test]
fn a_wrong_answer_to_a_write_fails_its_case_at_that_step() {
    let word = "expected the `write`";
    let refused = |refusal| WriteBody::Refused { refusal };
    for (body, words) in [
        (written(), word),
        (refused(Refusal::WriteIdReused), word),
        (refused(Refusal::DaemonBusy), "never sends"),
        (WriteBody::Answered(WriteOutcome::Denied), "request id"),
    ] {
        let mut provider = Faulty::new(None);
        // The case's first request is a Bind, whose id a row plants.
        provider.planted_write = Some((words != "request id", Box::new(move |_| body.clone())));
        let result = one_result(&mut provider, "write-not-listed");
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains(words)),
            "{words}: {result:?}"
        );
    }
    // A build of version 1 alone defines no `write`, so it refuses the line and denies none.
    let case = serde_json::from_value(text_of("write-on-version-1")).expect("it decodes");
    let report = run(&mut ScriptedProvider::new(), &[case], "one");
    let result = &report.cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(6), reason } if reason.contains("MalformedRequest")),
        "{result:?}"
    );
    let write = json!({"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
        "form": {"retire": {"key": "unwritten"}}, "expect": "denied"}});
    fails_behind_a_list_of_version_1(Faulty::new(Some(Fault::HidesVersion2)), write);
}

#[test]
fn a_write_arrives_at_its_gateway_under_the_handle_the_source_and_the_write_id_of_its_step() {
    for (file, handle_of, source) in [
        ("write-of-host-records", "g", "host_records"),
        ("write-of-an-alias", "g", "north"),
        ("write-under-another-handle", "h", "memory"),
        ("write-behind-an-end", "g", "memory"),
        ("write-before-bind", "", "memory"),
    ] {
        let mut provider = Faulty::new(None);
        assert_eq!(one_result(&mut provider, file), CaseResult::Pass);
        let handle = provider.binds.get(handle_of);
        let handle = handle.map_or(NO_BINDING, |(_, handle)| handle);
        // Of the form, its word and its content: the file names the pair by a reference.
        let text = |form: &Value| {
            let (word, members) = form.as_object().unwrap().iter().next().unwrap();
            json!([word, members.get("content")])
        };
        let sent = |(gateway, write): &(String, WriteRequest)| {
            let form = text(&serde_json::to_value(&write.form).unwrap());
            json!([gateway, write.handle, write.source, write.write_id, form])
        };
        let sent: Vec<_> = provider.writes.iter().map(sent).collect();
        let steps = text_of(file);
        let stated = steps["steps"].as_array().unwrap().iter();
        let stated = stated.filter_map(|step| step.get("write"));
        let stated = stated
            .map(|write| json!(["g", handle, source, write["write_id"], text(&write["form"])]));
        let stated: Vec<_> = stated.collect();
        assert!(sent.len() >= 8 && sent == stated, "{file}: {sent:?}");
    }
}

fn written() -> WriteBody {
    let (key, revision) = ("k".into(), 1);
    WriteBody::Answered(WriteOutcome::Written { key, revision })
}

/// A `write` that its binding allows needs `write` on `memory`: a provider that lists none leaves the case unserved, and
/// one that lists it is held to another word than `denied`, whatever the case expects.
#[test]
fn a_write_that_its_binding_allows_is_served_where_the_build_lists_it_and_is_not_denied() {
    let case = |versions| case_of_a_write(versions, "put", "written");
    let needed = Needed {
        source: "memory".into(),
        operation: Operation::Write,
    };
    let mut provider = ScriptedProvider::both_versions();
    let unserved = run(&mut provider, &[case(json!([2]))], "t");
    let not_served = CaseResult::NotServed { capability: needed };
    assert_eq!(unserved.cases[0].result, not_served);
    let answered = |fault, versions, body: WriteBody| {
        let mut provider = Faulty::new(fault);
        provider.planted_write = Some((true, Box::new(move |_| body.clone())));
        let case = case(versions);
        run(&mut provider, &[case], "t").cases.remove(0).result
    };
    assert_eq!(answered(None, json!([2]), written()), CaseResult::Pass);
    let denied = WriteBody::Answered(WriteOutcome::Denied);
    // The last provider binds version 1 of the two offered, which the `written` of the case takes for version 2.
    let version_1 = Some(Fault::ServesVersion1Alone);
    let rule = "exactly where its binding does not allow it";
    for (result, words) in [
        (answered(None, json!([2]), denied), "it answers Denied"),
        (answered(version_1, json!([1, 2]), written()), rule),
    ] {
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains(words)),
            "{result:?}"
        );
    }
    // Where the build lists `write` and both bindings allow it, one under the other gateway's handle is held to `denied`
    // still: that handle names no binding on this gateway, so nothing allows the `write`.
    let mut provider = Faulty::new(None);
    let denied = |_: &WriteForm| WriteBody::Answered(WriteOutcome::Denied);
    provider.planted_write = Some((true, Box::new(denied)));
    let result = one_result(&mut provider, "write-under-another-handle");
    assert_eq!(result, CaseResult::Pass);
}

#[test]
fn an_answer_to_a_write_fails_its_case_where_its_pair_is_out_of_bounds_or_ruled_out_by_the_form() {
    let long = "k".repeat(513);
    let long = long.as_str();
    let [zero, same, next, over]: [fn(u64) -> u64; 4] =
        [|_| 0, |sent| sent, |sent| sent + 1, |_| 1 << 53];
    let rows = [
        ("put", "written", "k", zero, true),
        ("put", "written", "", zero, false),
        ("put", "written", long, zero, false),
        ("put", "written", "k", over, false),
        ("correct", "written", "sent", next, true),
        ("correct", "written", "sent", zero, true),
        ("correct", "written", "sent", same, false),
        ("correct", "written", "k", next, false),
        ("correct", "changed", "sent", next, true),
        ("correct", "changed", "k", same, true),
        ("correct", "changed", "sent", same, false),
        ("correct", "changed", "", same, false),
        ("correct", "changed", long, same, false),
        ("correct", "changed", "k", over, false),
        ("retire", "written", "sent", same, true),
        ("retire", "written", "sent", next, false),
        ("retire", "written", "k", same, false),
        ("retire", "changed", "sent", next, true),
        ("retire", "changed", "sent", same, false),
    ];
    for (number, (form, word, named, revision, passes)) in rows.into_iter().enumerate() {
        let (named, is_written) = (named.to_owned(), word == "written");
        let mut provider = Faulty::new(None);
        let answer = move |form: &WriteForm| {
            let (sent, at) = match form {
                WriteForm::Put(_) => (String::new(), 0),
                WriteForm::Correct(form) => (form.key.clone(), form.revision),
                WriteForm::Retire(form) => (form.key.clone(), form.revision),
            };
            let key = if named == "sent" { sent } else { named.clone() };
            let revision = revision(at);
            WriteBody::Answered(match is_written {
                true => WriteOutcome::Written { key, revision },
                false => WriteOutcome::Changed { key, revision },
            })
        };
        provider.planted_write = Some((true, Box::new(answer)));
        let case = case_of_a_write(json!([2]), form, word);
        let result = run(&mut provider, &[case], "t").cases.remove(0).result;
        let fails = matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("answer names"));
        assert_eq!(
            (result == CaseResult::Pass, fails),
            (passes, !passes),
            "row {number}: {result:?}"
        );
    }
}

fn case_of_a_write(versions: Value, form: &str, expect: &str) -> Case {
    let content = json!({"category": "DECISION", "summary": "delta", "rationale": ""});
    let key = if expect == "changed" {
        "ahead"
    } else {
        "latest"
    };
    let mut members =
        json!({"put": {}, "correct": {"key": {key: "m"}}, "retire": {"key": {key: "m"}}})[form]
            .take();
    if form != "retire" {
        members["content"] = content;
    }
    let steps = json!([{"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "m"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": versions,
            "sources": ["memory"], "operations": ["write"], "expect": {"bound": {}}}},
        {"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
            "form": {form: members}, "expect": expect}}]);
    serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes")
}

fn text_of(file: &str) -> Value {
    let file = fixtures_version_2_dir().join(file).with_extension("json");
    let text = std::fs::read(&file).expect("the case file reads");
    serde_json::from_slice(&text).expect("the case file parses")
}

/// The judge holds the answers of an alias to its records also where the case states no memory and no outcome: each row
/// puts calls that state less in the place of a case's own, from the step on that fails.
#[test]
fn an_answer_of_an_alias_is_held_to_its_records_where_the_case_states_less() {
    let find = |sources: [&str; 2], expect: Value| {
        let sources: Vec<&str> = sources
            .into_iter()
            .filter(|source| !source.is_empty())
            .collect();
        vec![
            json!({"find": {"gateway": "g", "query": "delta", "sources": sources, "limit": 5, "deadline_ms": 1000, "expect": expect}}),
        ]
    };
    let reads_of = |source: &str, key: Value| {
        [("r", json!({})), ("s", json!({"equal_to": "r"}))].map(|(name, expect)| {
            json!({"read": {"gateway": "g", "source": source, "key": key.clone(), "deadline_ms": 1000, "name": name, "expect": expect}})
        }).to_vec()
    };
    let reads = |memory: &str| reads_of("south", json!({"latest": memory}));
    let lost = Fault::PassesOverTheLoss;
    let one = json!({"count": 1});
    let without_older = || json!({"excludes": ["older"]});
    let rows = [
        (
            Fault::SearchesADeniedSource,
            8,
            find(["east", ""], json!({"count": 0})),
            "reported denied exactly where",
        ),
        (
            Fault::TellsAnUnwrittenKey,
            8,
            reads_of("east", json!("unwritten")),
            "answers denied exactly where",
        ),
        (
            Fault::NamesAnotherRevision,
            8,
            find(["south", ""], one),
            "revision its memory never held",
        ),
        (
            Fault::NamesTheFirstSource,
            8,
            find(["north", "south"], json!({"count": 2})),
            "by the result's source",
        ),
        (
            Fault::PassesOverTheScanBound,
            8,
            find(["north", ""], without_older()),
            "\"older\" is found",
        ),
        (
            Fault::ChangesAnUnwrittenKey,
            8,
            reads_of("south", json!("unwritten")),
            "no record stands under the unwritten key",
        ),
        (
            Fault::ReadsAcrossSources,
            8,
            reads("newer"),
            "neither content nor changed",
        ),
        (Fault::LosesContent, 8, reads("alone"), "is not missing"),
        (
            lost,
            10,
            find(["south", ""], without_older()),
            "unavailable store finds no memory",
        ),
        (
            lost,
            10,
            reads("alone"),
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

/// The answers ahead of a `reach` show whether the build serves version 2, by what a refusal lists or by the version bound
/// of those offered, and the answer to a `reach` on a gateway with no binding agrees with them.
#[test]
fn a_reach_answers_as_the_versions_that_the_answers_ahead_of_it_show() {
    let case = |version: Value, bind: Value, expect: Value| {
        let on = if expect["refused"] == "daemon_busy" {
            "g"
        } else {
            "z"
        };
        let steps = json!([{"workspace": {"name": "a"}}, {"workspace": {"name": "b"}},
            {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": version,
                "sources": ["north"], "operations": ["reach"], "expect": bind}},
            {"reach": {"gateway": on, "sources": [{"source": "north", "workspace": "b"}], "expect": expect}}]);
        serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes")
    };
    let (denied, refused) = (json!("denied"), json!({"refused": "malformed_request"}));
    let unsupported = (json!([9]), json!({"refused": "unsupported_version"}));
    let open = (json!([1, 2]), json!({"bound": {}}));
    let planted = |fault, body| {
        let mut provider = Faulty::new(fault);
        provider.planted = Some((true, body));
        provider
    };
    let refusal = Refusal::MalformedRequest;
    let refuses = planted(None, ReachBody::Refused { refusal });
    let hides = Faulty::new(Some(Fault::HidesVersion2));
    let denies = planted(
        Some(Fault::ServesVersion1Alone),
        answered(ReachOutcome::Denied),
    );
    let refusal = Refusal::DaemonBusy;
    let busy = planted(
        Some(Fault::ServesVersion1Alone),
        ReachBody::Refused { refusal },
    );
    let is_busy = json!({"refused": "daemon_busy"});
    let rows: [(Box<dyn Provider>, _, _, _); 7] = [
        (Box::new(busy), &open, &is_busy, false),
        (
            Box::new(ScriptedProvider::both_versions()),
            &unsupported,
            &denied,
            true,
        ),
        (Box::new(hides), &unsupported, &denied, false),
        (
            Box::new(ScriptedProvider::new()),
            &unsupported,
            &refused,
            true,
        ),
        (Box::new(refuses), &unsupported, &refused, false),
        (
            Box::new(ScriptedProvider::both_versions()),
            &open,
            &denied,
            true,
        ),
        (Box::new(denies), &open, &denied, false),
    ];
    for (number, (mut provider, (versions, bind), expect, passes)) in rows.into_iter().enumerate() {
        let case = case(versions.clone(), bind.clone(), expect.clone());
        let report = run(&mut *provider, &[case], "t");
        let result = &report.cases[0].result;
        let shown = |reason: &str| reason.contains("both served and not served");
        let failed = matches!(result, CaseResult::Fail { step: Some(3), reason } if shown(reason));
        assert!(
            report.passed == passes && failed != passes,
            "row {number}: {result:?}"
        );
    }
}

/// The list of a refusal agrees with each version that the case saw bound or a `reach` showed, and with the list of each
/// other refusal; and a capability that a build lists for one version alone fails no run.
#[test]
fn the_versions_that_refusals_list_agree_with_every_answer_of_the_case() {
    let bind = |gateway: &str, version: u32, expect: Value| {
        json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s", "versions": [version],
            "sources": ["memory"], "operations": ["find"], "expect": expect}})
    };
    let unsupported = || json!({"refused": "unsupported_version"});
    let reach = json!({"reach": {"gateway": "z", "sources": [{"source": "north", "workspace": "a"}], "expect": "denied"}});
    let bound = || json!({"bound": {}});
    let steps = json!([{"workspace": {"name": "a"}}, reach, bind("g", 1, bound()), bind("h", 9, unsupported()),
        bind("h", 8, unsupported())]);
    let rows = [
        (None, None),
        (
            Some(Fault::HidesVersion1),
            Some((3, "version 1 both served and not served")),
        ),
        (
            Some(Fault::HidesVersion2),
            Some((3, "version 2 both served and not served")),
        ),
        (
            Some(Fault::ChangesItsList),
            Some((4, "other served versions")),
        ),
    ];
    for (fault, failure) in rows {
        let case =
            serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes");
        let result = run(&mut Faulty::new(fault), &[case], "t")
            .cases
            .remove(0)
            .result;
        let held = match (&result, failure) {
            (CaseResult::Fail { step, reason }, Some((at, words))) => {
                *step == Some(at) && reason.contains(words)
            }
            (result, failure) => *result == CaseResult::Pass && failure.is_none(),
        };
        assert!(held, "{fault:?}: {result:?}");
    }
    let of = |version: u32| {
        let mut bind = bind("g", version, bound());
        bind["bind"]["operations"] = json!(["read"]);
        let read = json!({"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 1000, "expect": {"outcome": "missing"}}});
        let steps = [json!({"workspace": {"name": "a"}}), bind, read];
        serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes")
    };
    let mut provider = Faulty::new(Some(Fault::ListsNoReadOnVersion2));
    let report = run(&mut provider, &[of(1), of(2)], "t");
    assert!(report.passed && report.not_served.len() == 1, "{report:?}");
}

/// A Find with candidates on a gateway that holds no binding is held to what every version bound so far lists, and to
/// nothing where they differ.
#[test]
fn an_unbound_find_with_candidates_is_held_to_no_list_that_its_version_may_not_share() {
    let bind = |gateway: &str, version: u32| {
        json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s", "versions": [version],
            "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}})
    };
    let candidate = json!({"source": "memory", "key": "k", "revision": 1, "fields": ["delta"]});
    let find = json!({"find": {"gateway": "z", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "candidates": [candidate], "expect": {"refused": "malformed_request"}}});
    let result = |binds: Vec<Value>| {
        let steps = [
            vec![json!({"workspace": {"name": "a"}})],
            binds,
            vec![find.clone()],
        ]
        .concat();
        let case =
            serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes");
        let mut provider = Faulty::new(Some(Fault::ListsCandidatesOnVersion1));
        run(&mut provider, &[case], "t").cases.remove(0).result
    };
    assert!(matches!(
        result(vec![bind("g", 1)]),
        CaseResult::Fail { step: Some(2), .. }
    ));
    assert_eq!(result(vec![bind("g", 1), bind("h", 2)]), CaseResult::Pass);
}

type Planted = Box<dyn Fn(&WriteForm) -> WriteBody>;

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
    /// The same for its first `end`.
    planted_end: Option<(bool, EndBody)>,
    /// The same for its first `write`, beside which each Bind answer lists `write` for `memory`.
    planted_write: Option<(bool, Planted)>,
    /// Each `write` that the case sent, with its gateway.
    writes: Vec<(String, WriteRequest)>,
    /// The aliases that an `end` named under a fault that keeps it from the provider.
    ended: HashSet<String>,
    /// How many `end`s were answered `ended`, and how many `denied`.
    ends: (usize, usize),
    /// Whether the store is lost under `MapsBehindTheLoss`, which keeps the loss from the provider.
    lost: bool,
    /// The keys of the live memories.
    stored: HashSet<String>,
    /// The ids of the case's workspaces.
    workspaces: Vec<String>,
}

impl Faulty {
    fn new(fault: Option<Fault>) -> Self {
        Self {
            inner: match fault {
                Some(Fault::ServesVersion1Alone) => ScriptedProvider::new(),
                _ => ScriptedProvider::both_versions(),
            },
            fault,
            binds: HashMap::new(),
            moved: HashMap::new(),
            waiting: None,
            refusals: 0,
            planted: None,
            planted_end: None,
            planted_write: None,
            writes: Vec::new(),
            ended: HashSet::new(),
            ends: (0, 0),
            lost: false,
            stored: HashSet::new(),
            workspaces: Vec::new(),
        }
    }

    /// Whether the fault passes over the members of a call.
    fn drops(&self, fault: Fault, extra: &Map<String, Value>) -> bool {
        let text = Value::from(extra.clone()).to_string();
        let named = || self.workspaces.iter().any(|id| text.contains(id.as_str()));
        self.has(fault) || self.has(Fault::ServesAMemberThatNamesAWorkspace) && named()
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

impl Faulty {
    /// Under the fault, ends the alias that the member `end` of the call's line names.
    fn ends_by_a_member(
        &mut self,
        fault: Fault,
        gateway: &str,
        handle: &str,
        extra: &Map<String, Value>,
    ) -> Result<(), ProviderError> {
        let Some(source) = extra.get("end").and_then(Value::as_str) else {
            return Ok(());
        };
        if self.has(fault) {
            let request = EndRequest {
                request_id: "by-a-member".into(),
                handle: handle.to_owned(),
                source: Some(source.to_owned()),
            };
            let extra = Map::new();
            self.inner.end(gateway, &Sent { request, extra })?;
        }
        Ok(())
    }
}

impl Provider for Faulty {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        *self = Self {
            planted: self.planted.take(),
            planted_end: self.planted_end.take(),
            planted_write: self.planted_write.take(),
            ..Self::new(self.fault)
        };
        self.inner
            .open(scan_bound.filter(|_| !self.has(Fault::PassesOverTheScanBound)))
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        if self.has(Fault::FindsARetiredRecord) && matches!(statement, Statement::Retire { .. }) {
            return Ok(None);
        }
        let mut seeded = statement.clone();
        if self.has(Fault::KeepsAnExpiredMemory)
            && let Statement::Put { memory, .. } = &mut seeded
        {
            memory.content.category = "DECISION".into();
        }
        let stored = self.inner.seed(&seeded)?;
        self.stored
            .extend(stored.iter().map(|pair| pair.key.clone()));
        if let Statement::Workspace { workspace, .. } = statement {
            self.workspaces.push(workspace.clone());
        }
        if let Statement::Retire { key, .. } = statement {
            self.stored.remove(key);
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.lost |= self.has(Fault::MapsBehindTheLoss) && *state == StoreState::Unavailable;
        if (self.lost || self.has(Fault::PassesOverTheLoss)) && *state == StoreState::Unavailable {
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
        if self.fault == Some(Fault::AllowsEveryFind) {
            operations.push("find".into());
            operations.sort();
            operations.dedup();
        }
        if self.fault == Some(Fault::AllowsEveryOperation) {
            *operations = vec!["find".into(), "read".into(), "reach".into()];
        }
        let mut answer = self.inner.bind(gateway, &altered)?;
        if let BindBody::Bound {
            version,
            handle,
            capabilities,
            ..
        } = &mut answer.body
        {
            if self.fault == Some(Fault::ListsNoReadOnVersion2) && *version == 2 {
                capabilities[0].operations = vec![Operation::Find];
            }
            if self.planted_write.is_some() {
                capabilities[0].operations.push(Operation::Write);
            }
            if self.fault == Some(Fault::ListsCandidatesOnVersion1) {
                capabilities[0].candidates = *version == 1;
            }
            if self.fault == Some(Fault::ListsHostRecordsWithoutCandidates) && *version == 2 {
                capabilities[1].candidates = false;
            }
            if self.fault == Some(Fault::ListsHostRecordsForRead) && *version == 2 {
                capabilities[1].operations.push(Operation::Read);
            }
            if self.fault == Some(Fault::ListsAnAlias) && *version == 2 {
                let mut alias = capabilities[0].clone();
                alias.source = "north".into();
                capabilities.push(alias);
            }
            if altered.request.versions != sent.request.versions {
                *version = 1;
            }
            (self.binds).insert(gateway.to_owned(), (sent.clone(), handle.clone()));
            if let Some(reach) = self.waiting.take() {
                self.map(gateway, &reach, &reach.request.sources);
            }
        }
        if let BindBody::Refused {
            versions: Some(served),
            ..
        } = &mut answer.body
        {
            self.refusals += 1;
            match self.fault {
                Some(Fault::HidesVersion2) => served.retain(|version| *version == 1),
                Some(Fault::HidesVersion1) => served.retain(|version| *version == 2),
                Some(Fault::ChangesItsList) => served.truncate(3 - self.refusals),
                _ => {}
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
        if self.lost {
            self.inner.reach(gateway, sent)?;
            let request_id = Some(sent.request.request_id.clone());
            let refusal = Refusal::DaemonUnreachable;
            let body = ReachBody::Refused { refusal };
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
        let spent =
            |fault| matches!(fault, Fault::SpendsItsReachOnRefusal(n) if n <= self.refusals);
        if self.fault.is_some_and(spent) {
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
            Some(Fault::ResolvesAheadOfDenied) if denied => {
                let other = format!("{gateway}, again");
                let mut again = sent.clone();
                again.request.sources.retain(listed);
                match self.bind(&other, &bind)?.body {
                    BindBody::Refused { refusal, .. } => {
                        answer.body = ReachBody::Refused { refusal };
                    }
                    BindBody::Bound { handle, .. } => {
                        again.request.handle = handle;
                        let twin = self.inner.reach(&other, &again)?.body;
                        if matches!(twin, ReachBody::Refused { .. }) {
                            answer.body = twin;
                        }
                    }
                }
            }
            Some(Fault::MapsOnVersion1) if bind.request.versions == [1] => {
                answer.body = answered(ReachOutcome::Denied);
            }
            Some(Fault::MapsWithoutTheWord)
                if !bind.request.operations.contains(&"reach".into()) =>
            {
                answer.body = answered(ReachOutcome::Denied);
            }
            Some(Fault::MapsAnEndedAlias)
                if entries
                    .iter()
                    .any(|entry| self.ended.contains(&entry.source)) =>
            {
                answer.body = answered(ReachOutcome::Denied);
            }
            _ => {}
        }
        Ok(answer)
    }

    fn end(&mut self, gateway: &str, sent: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        if let Some((echoes, body)) = self.planted_end.take() {
            let request_id = Some("conformance-1".to_owned());
            let request_id = request_id
                .filter(|_| !echoes)
                .or(Some(sent.request.request_id.clone()));
            return Ok(EndAnswer { request_id, body });
        }
        let mut altered = sent.clone();
        let kept = [
            Fault::EndsNothing,
            Fault::KeepsItsPlaces,
            Fault::MapsAnEndedAlias,
        ];
        if kept.into_iter().any(|fault| self.has(fault)) {
            self.ended.extend(sent.request.source.clone());
            // A name no Bind of the cases lists, whose end takes nothing from the binding.
            altered.request.source = Some("nowhere".into());
        }
        let mut answer = self.inner.end(gateway, &altered)?;
        let said = |outcome| EndBody::Answered { outcome };
        if answer.body == said(EndOutcome::Denied) {
            self.ends.1 += 1;
            if self.has(Fault::EndsThoughDenied(self.ends.1)) {
                self.inner.close(gateway)?;
            }
        }
        if answer.body == said(EndOutcome::Ended) {
            self.ends.0 += 1;
            if self.has(Fault::DeniesAnEnd(self.ends.0)) {
                answer.body = said(EndOutcome::Denied);
            }
            if self.has(Fault::BindsBehindAnEnd) && sent.request.source.is_none() {
                self.inner.close(gateway)?;
            }
            if self.has(Fault::EndsOnEveryGateway) {
                for (other, (_, handle)) in &self.binds {
                    altered.request.handle.clone_from(handle);
                    self.inner.end(other, &altered)?;
                }
            }
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let own = Some(sent.request.request_id.clone());
        let is_reused = (self.writes.iter()).any(|(_, w)| w.write_id == sent.request.write_id);
        (self.writes).push((gateway.to_owned(), sent.request.clone()));
        if let Some((echoes, body)) = self.planted_write.take() {
            let body = body(&sent.request.form);
            let request_id = Some("conformance-1".to_owned());
            let request_id = request_id.filter(|_| !echoes).or(own);
            return Ok(WriteAnswer { request_id, body });
        }
        if self.has(Fault::AppliesADeniedWrite(self.writes.len())) {
            let statement = match sent.request.form.clone() {
                WriteForm::Put(put) => Statement::Put {
                    // The memories of these cases stand in the last workspace declared.
                    workspace: self.workspaces.last().expect("one").clone(),
                    memory: Memory {
                        content: put.content,
                        writer: "assistant".into(),
                        lineage: "by-a-write".into(),
                    },
                },
                WriteForm::Correct(correct) => Statement::Correct {
                    key: correct.key,
                    revision: correct.revision,
                    summary: correct.content.summary,
                    rationale: correct.content.rationale,
                },
                WriteForm::Retire(retire) => Statement::Retire {
                    key: retire.key,
                    revision: retire.revision,
                },
            };
            self.inner.seed(&statement)?;
        }
        let mut answer = self.inner.write(gateway, sent)?;
        let (form, key) = match &sent.request.form {
            WriteForm::Put(_) => return Ok(answer),
            WriteForm::Correct(correct) => ("correct", &correct.key),
            WriteForm::Retire(retire) => ("retire", &retire.key),
        };
        let is_unwritten = key.starts_with(UNWRITTEN_KEY);
        let is_missing = is_unwritten || !self.stored.contains(key);
        if is_missing && self.has(Fault::TellsAKeyOfAWrite(form, is_unwritten, is_reused)) {
            answer.body = WriteBody::Answered(WriteOutcome::Missing);
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let fault = Fault::EndsByAMemberOfAFind;
        self.ends_by_a_member(fault, gateway, &sent.request.handle, &sent.extra)?;
        let mut sent = sent.clone();
        let gateway = self.route(gateway, &mut sent.request.handle);
        if self.drops(Fault::PassesOverMembersOfAFind, &sent.extra) {
            sent.extra.clear();
        }
        if self.has(Fault::FindsUnderAnyHandle) {
            sent.request.handle.clone_from(&self.binds[&gateway].1);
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
            if self.has(Fault::KeepsItsPlaces) {
                results.retain(|result| !self.ended.contains(&result.source));
                let ended = (sources.iter_mut()).filter(|r| self.ended.contains(&r.source));
                ended.for_each(|report| report.coverage = Coverage::Denied);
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
            for report in sources.iter_mut() {
                if self.has(Fault::SearchesADeniedSource) && report.coverage == Coverage::Denied {
                    let freshness = Freshness::Current;
                    report.coverage = Coverage::Complete { freshness };
                }
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let fault = Fault::EndsByAMemberOfARead;
        self.ends_by_a_member(fault, gateway, &sent.request.handle, &sent.extra)?;
        let mut sent = sent.clone();
        let gateway = self.route(gateway, &mut sent.request.handle);
        if self.drops(Fault::PassesOverMembersOfARead, &sent.extra) {
            sent.extra.clear();
        }
        let mut answer = self.inner.read(&gateway, &sent)?;
        let ReadBody::Answered(outcome) = &mut answer.body else {
            return Ok(answer);
        };
        if self.has(Fault::ReadsTheHeadAtAnyRevision)
            && let ReadOutcome::Changed { revision, .. } = outcome
        {
            sent.request.revision = *revision;
            return self.inner.read(&gateway, &sent);
        }
        let unwritten = !self.stored.contains(&sent.request.key);
        if self.has(Fault::TellsAnUnwrittenKey) && *outcome == ReadOutcome::Denied && unwritten {
            *outcome = ReadOutcome::Missing;
        }
        if self.has(Fault::ChangesAnUnwrittenKey) && *outcome == ReadOutcome::Missing && unwritten {
            let key = sent.request.key.clone();
            *outcome = ReadOutcome::Changed { key, revision: 1 };
        }
        if self.has(Fault::LosesContent) && matches!(outcome, ReadOutcome::Content { .. }) {
            *outcome = ReadOutcome::Missing;
        }
        if self.has(Fault::ServesTheTextOfADeniedCorrect)
            && let ReadOutcome::Content { content, .. } = outcome
        {
            let sent_for_it = |(_, write): &(String, WriteRequest)| match &write.form {
                WriteForm::Correct(correct) if correct.key == sent.request.key => {
                    Some(correct.content.clone())
                }
                _ => None,
            };
            if let Some(text) = self.writes.iter().find_map(sent_for_it) {
                *content = text;
            }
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
