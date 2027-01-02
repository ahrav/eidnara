//! Version 2's cases, `fixtures-version-2`, and version 3's of `capture` and of a blank category, on the scripted provider that serves every
//! version: they pass there beside the release's own, and each fails on that provider with one planted fault, at the step that holds the rule
//! the fault breaks. A fault keeps the word of the answer it stands behind wherever it can, so that what fails the case
//! is what the binding then reaches.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

#[path = "own_cases/at_version_3.rs"]
mod at_version_3;
mod own_cases;

use at_version_3::{ANSWERED_OTHERWISE, at_version_3};

use portable_conformance::{
    CaptureCallForm, Case, CaseReport, CaseResult, Lacked, Memory, NO_BINDING, Needed, Opened,
    Provider, ProviderError, Quotation, ScriptedProvider, Sent, SentCapture, Speaker, Statement,
    Step, StoreState, Stored, UNWRITTEN_KEY, WriteExpect, WriteStep, fixtures_dir,
    fixtures_version_2_dir, fixtures_version_3_dir, load_cases, run,
};
use portable_contract::{
    Attribution, Author, BindAnswer, BindBody, BindRequest, Candidate, CaptureAnswer, CaptureBody,
    CaptureOutcome, CorrectForm, Coverage, EndAnswer, EndBody, EndOutcome, EndRequest, FindAnswer,
    FindBody, FindRequest, FindResult, Freshness, Gap, HOST_RECORDS_SOURCE, Label, LeasedWork,
    MAX_REVISION, MemoryContent, Operation, PutForm, ReachAnswer, ReachBody, ReachOutcome,
    ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Retention,
    RetireForm, Scope, Unsupported, UnsupportedReason, WRITE_ID_BYTES, WriteAnswer, WriteBody,
    WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Map, Value, json};

/// The first Find of `four-workspaces` ranks four workspaces at once: it names a memory of each, and the judge takes each
/// under the alias that reaches it alone. A provider that lists none of the four words leaves each case that names one
/// unserved with that word, and passes every other.
#[test]
fn version_2s_cases_pass_beside_the_release_whose_results_stand_as_on_the_provider_of_version_1() {
    let mut cases = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    let own = cases.len();
    assert_eq!(own, 76);
    cases.extend(load_cases(&fixtures_dir()).expect("the release's cases load"));
    let both = run(&mut serving_a_write(), &cases, "both");
    for case in &both.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert!(both.passed, "{both:?}");
    assert_eq!(both.contract_version, 1);
    assert_eq!(Vec::from_iter(both.bound_versions), [1, 2]);
    let release = run(&mut ScriptedProvider::new(), &cases[own..], "one");
    assert_eq!(release.bound_versions, BTreeSet::from([1]));
    assert_eq!(both.cases[own..], release.cases);
    let mut without = ScriptedProvider::both_versions().with_write();
    let without = run(&mut without, &cases[..own], "both");
    let [capture, select, summarize, edit] = FOUR;
    let unserved = [
        ("capture-alone", capture),
        ("capture-without-infer", capture),
        ("words-on-version-1", capture),
        ("capture-by-no-author", capture),
        ("capture-offer-twice", capture),
        ("capture-behind-a-reach", capture),
        ("select-alone", select),
        ("select-and-edit-without-infer", select),
        ("summarize-alone", summarize),
        ("summarize-without-infer", summarize),
        ("edit-alone", edit),
    ];
    let unserved = unserved.map(|(file, operation)| {
        let capability = Needed {
            source: "memory".into(),
            operation,
        };
        let name = text_in(fixtures_version_2_dir(), file)["name"].clone();
        (
            name.as_str().expect("a name").to_owned(),
            CaseResult::NotServed {
                capability: Lacked::Capability(capability),
            },
        )
    });
    let mut unserved = HashMap::from(unserved);
    for case in without.cases {
        let expected = unserved.remove(&case.name).unwrap_or(CaseResult::Pass);
        assert_eq!(case.result, expected, "{}", case.name);
    }
    assert!(unserved.is_empty(), "{unserved:?}");
    assert!(without.passed);
}

/// The scripted provider that lists every operation of version 2's cases, in the mode that serves a `write`.
fn serving_a_write() -> ScriptedProvider {
    ScriptedProvider::optional_operations().with_write()
}

/// In either order of the two. Without the rule, the case of the version that lists none reads as not served and the run
/// passes. A build lists `capture` under version 3 and under no other, or under every one, and not under version 2 alone.
#[test]
fn a_build_that_lists_a_word_under_one_version_alone_fails_a_run_that_binds_both() {
    let cases = ["capture-alone", "words-on-version-1"];
    let cases = cases.map(|file| serde_json::from_value(text_of(file)).expect("it decodes"));
    let [version_2, version_1]: [Case; 2] = cases;
    let version_3 = at_version_3(version_2.clone());
    let fails = |fault: Fault, cases: &[Case; 2], words: &str| {
        let report = run(&mut Faulty::new(Some(fault)), cases, "t");
        assert!(
            matches!(&report.cases[1].result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
            "{fault:?}: {report:?}"
        );
    };
    for [one, other] in [[&version_2, &version_1], [&version_1, &version_2]] {
        let cases = [one.clone(), other.clone()];
        let (capture, write) = (Operation::Capture, Operation::Write);
        fails(
            Fault::ListsUnder(capture, &[2]),
            &cases,
            "for every binding of versions 1 and 2",
        );
        fails(
            Fault::ListsUnder(write, &[2]),
            &cases,
            "for every binding of either version",
        );
    }
    for [one, other] in [[&version_2, &version_3], [&version_3, &version_2]] {
        let cases = [one.clone(), other.clone()];
        let without_3 = Fault::ListsUnder(Operation::Capture, &[1, 2]);
        fails(
            without_3,
            &cases,
            "and for these too where it lists it for those",
        );
        let under_3 = Fault::ListsUnder(Operation::Capture, &[3]);
        let report = run(&mut Faulty::new(Some(under_3)), &cases, "t");
        assert!(report.passed, "{report:?}");
        let served = |case: &CaseReport| case.result == CaseResult::Pass;
        assert_eq!(report.cases.iter().filter(|case| served(case)).count(), 1);
    }
}

/// The build lists `capture` and `select` and no `summarize`, which the Bind lists beside `capture`, so the case is unserved.
/// The answer is still held to naming `capture`, and to naming nothing else.
#[test]
fn a_wrong_unsupported_fails_a_case_that_the_build_would_leave_unserved() {
    let lacks = |word| json!({"operation": word, "reason": "needs_inference"});
    let both = json!({"unsupported": [lacks("capture"), lacks("summarize")]});
    let case = two_workspaces(json!(["find", "capture", "summarize"]), both);
    let result = |names| {
        let mut provider = Faulty::new(Some(Fault::ListsCaptureAndSelect(names)));
        run(&mut provider, std::slice::from_ref(&case), "t")
            .cases
            .remove(0)
            .result
    };
    let capability = Needed {
        source: "memory".into(),
        operation: Operation::Summarize,
    };
    let unserved = CaseResult::NotServed {
        capability: Lacked::Capability(capability),
    };
    assert_eq!(result(&[Operation::Capture]), unserved);
    let wrong: [&[Operation]; 3] = [
        &[],
        &[Operation::Select],
        &[Operation::Capture, Operation::Select],
    ];
    for names in wrong {
        let result = result(names);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("expected the binding's `unsupported`")),
            "{names:?}: {result:?}"
        );
    }
}

const FOUR: [Operation; 4] = [
    Operation::Capture,
    Operation::Select,
    Operation::Summarize,
    Operation::Edit,
];

const MEMBER: &str = "capture-with-a-member-that-turns-a-word-on";

const NO_TIME: &str = "capture-said-at-no-time";
const TIMED: &str = "capture-with-the-time-of-a-part";

const ANOTHER: &str = "capture-work-of-another-binding";

const REFUSED: &str = "capture-refused";

const CANCELLED: &str = "capture-cancelled";

const FAILED: &str = "capture-failed";

const SECOND: &str = "capture-second-lease";

const TRANSIENT: &str = "capture-of-a-transient-source";

const ALIAS: &str = "capture-of-an-alias";

const REACHED: &str = "capture-by-the-assistant-behind-a-reach";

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
    /// A retirement or an erase leaves its record in the memory, where a Find returns it.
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
    /// A Bind answer of version 1, or of version 2, lists candidates for `memory`, which the provider takes on neither.
    ListsCandidatesOnVersion1,
    ListsCandidatesOnVersion2,
    NamesTheFirstSource,
    /// Each source searched reports what the first of them does.
    ReportsOneCoverage,
    /// A Find on this gateway reports the first source that it read whole `partial`, as cut at the scan bound.
    CallsAWholeSourcePartial(&'static str),
    /// An entry's directory maps it with no statement, or never maps it.
    TakesADirectoryForAStatement,
    PassesOverTheStatement,
    NamesAnotherRevision,
    /// The store answers on behind its loss.
    PassesOverTheLoss,
    /// Every binding is served as one of alice's.
    BindsAsAlice,
    /// A Bind's principal with this text in it is folded to the other.
    FoldsAPrincipal(&'static str, &'static str),
    /// A Find that its scan did not cut answers `partial` with `scan_bound` where another gateway's Find of the same words
    /// is cut behind the same results: the bound is asked of the records ahead of what the binding may see.
    BoundsAheadOfTheReader,
    /// A Read on a binding of version 1 that the records answer `missing` answers `changed` where another gateway's Read
    /// of the pair does: the revisions are compared ahead of what the binding may see.
    ComparesAheadOfTheReader,
    /// A result under version 2 carries no provenance, or a host's own record does.
    SendsNoProvenance,
    SendsACandidatesProvenance,
    /// A Read answers no author, or a note to the workspace answers its author as the one it applies to.
    NamesNoAuthor,
    AppliesANoteToItsAuthor,
    /// A result under version 2 says of each record that the whole workspace reads it.
    CallsEachResultShared,
    /// A result under version 2 names no author, a Read says of an own note that the whole workspace reads it, or a Read
    /// under version 1 names an author.
    NamesNoAuthorInAFind,
    CallsAReadRecordShared,
    NamesAnAuthorOnVersion1,
    /// A Bind is answered as if the members the contract does not define were left out.
    PassesOverMembersOfABind,
    /// A Bind answer of version 2 names no retention class for `memory`, calls `host_records` durable, or names the
    /// classes at the first Bind of the run alone; one of version 1 calls `host_records` transient.
    NamesNoClassForMemory,
    CallsHostRecordsDurable,
    NamesItsClassesOnce,
    NamesAClassOnVersion1,
    /// A result of `host_records` holds its candidate's first field in place of the key.
    AnswersAFieldOfTheCandidate,
    /// A result of `host_records` holds a label.
    LabelsAHostsRecord,
    /// A result of `host_records` holds its key with the white space at its start or at its end taken off, a revision of
    /// 1 for one sent at 0, or the largest revision but one for one sent at the largest.
    TrimsTheStartOfAKey,
    TrimsTheEndOfAKey,
    CountsARevisionFromOne,
    EndsARevisionBelowTheLargest,
    /// A candidate that the ranking left out is answered behind the others, where the limit leaves room.
    AnswersACandidateWithNoTerm,
    /// A Read of `host_records` answers for a key that a Find carried where the Bind allowed Read, and `denied` for every
    /// other.
    ServesAReturnedCandidate,
    /// A candidate is ranked by the fields its key was first sent with.
    RanksByTheFirstText,
    /// A result of `host_records` holds the revision that the key was first sent at.
    AnswersTheFirstRevision,
    /// A Find of `host_records` that carries no candidate, with no member or an empty list, is answered `complete` from the
    /// last one sent ahead of it.
    AnswersKeptCandidates,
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
    /// A Read of a pair that the gateway's binding read ahead of the `end` of that binding answers, behind it, the
    /// content it answered then.
    ReadsWhatItReadAheadOfTheEnd,
    /// A gateway whose binding an `end` has ended takes another Bind.
    BindsBehindAnEnd,
    /// A Find or a Read that is refused for a member `end` ends the alias that the member names.
    EndsByAMemberOfAFind,
    EndsByAMemberOfARead,
    /// The fault returns `missing` for a matching `correct` or `retire` whose key starts with `UNWRITTEN_KEY` or is absent
    /// from `self.stored`. The first flag selects whether the key has that prefix, the second whether an earlier `write`
    /// had the same `write_id`.
    TellsAKeyOfAWrite(&'static str, bool, bool),
    /// The `write` of this number answers `denied`, or `missing`, and takes effect in the workspace that the case's
    /// memories stand in.
    AppliesADeniedWrite(usize),
    /// This category of white space alone is taken for one that names something.
    TakesABlankCategory(&'static str),
    /// A category of white space alone is refused as an empty one is.
    RefusesABlankCategory,
    /// A Read answers, at the pair that stands, the text of a `correct` of its key that was denied: a text written in
    /// place, which no Find shows, since none holds a rationale.
    ServesTheTextOfADeniedCorrect,
    /// A `write` of this form answers `written` and stores nothing.
    StoresNothing(&'static str),
    /// Each `put` and `correct` stores its content under a second key too, whatever it answers.
    StoresItsContentTwice,
    /// A `write` of this form stores its content in the first workspace too.
    StoresElsewhereToo(&'static str),
    /// The `write` of this number stores its content in the first workspace too, as a note of this principal's own.
    StoresAnOwnCopy(usize, &'static str),
    /// Behind a `write` each Find, or each Read, is answered as one of the gateway that sent it.
    FindsAsTheWriter,
    ReadsAsTheWriter,
    /// Each `write` of this form takes effect as one of the gateway that sent the first `write`, whose principal its
    /// revision then names.
    WritesAsTheFirstWriter(&'static str),
    /// A `retire` of a record that a `put` started and a `correct` moved answers `written` and leaves it live.
    KeepsACorrectedRecord,
    /// A `retire` that is `written` takes the record out of the answers on its own gateway alone.
    RetiresForItsSenderAlone,
    /// A `write` whose Bind listed no Read is denied.
    DeniesAWriteWithoutRead,
    /// A `put` answers the key of a memory that stands, or a `correct` the first revision of its key.
    AnswersAStandingKey,
    AnswersTheRevisionBeforeACorrect,
    /// A `write` of this form at another revision than the head's takes effect, and answers so or `changed`.
    WritesAtAnyRevision(&'static str),
    WritesThoughChanged(&'static str),
    /// A `changed` answer to a `write` names a revision that the head never held.
    NamesNoHead,
    /// The `write` of this number, which is to answer `missing`, answers `changed`.
    TellsTheKeyOfAWrite(usize),
    /// A record that a `put` started has another source kind and lineage than the scripted provider's own.
    ChoosesAnotherProvenance,
    /// A copy of `memory` that a store state put behind answers each later Find as the last one ahead of it was answered,
    /// and with this author where one is named.
    AnswersFromTheCopy(Option<&'static str>),
    /// A store state that puts a copy of `memory` behind is taken and changes nothing: each Find answers the records.
    KeepsNoCopy,
    /// A `put` is stored in the plain workspace that the case declares last, beside the project of its binding, and answers
    /// that record's pair.
    PutsBesideTheProject,
    /// The store tells a `write` sent again by this too: each line is a first one, or each under another handle, from another
    /// host session or workspace name, behind a restart or a retirement, or with other members under its `write_id`.
    TellsAResendBy(&'static str),
    /// The `write` of this number is taken for the first one under its `write_id`, whatever its own members.
    TakesTheFirstFor(usize),
    /// A `write_id` that was sent before is answered as on the gateway that sent it last, whatever this gateway's binding.
    AnswersAsTheLastSender,
    /// A `write` sent again is answered as the first time and stores its content under a second key.
    StoresAgainAtAResend,
    /// A `correct` or a `put` sent again is answered with the head's pair, or a `correct` is applied to the head behind its
    /// first answer.
    AnswersAResendAtTheHead,
    AppliesAResendToTheHead,
    /// A `write_id` is told by its principal alone, in whichever workspace it was sent, or by the principal and the directory
    /// that its Bind states with no mapping.
    TellsNoWorkspaceOfAWrite,
    TellsAWriteByItsDirectory,
    /// A `write_id` that another principal of the workspace, or the same principal in another workspace, sent with other members
    /// is refused as spent.
    SpendsTheIdOfAnother(&'static str),
    /// A `put` of a text that its gateway has put under another `write_id` is answered with that record and writes nothing.
    TakesAnEqualTextForAResend,
    /// A `put` sent again is answered as the first time, and its text then stands at the head's pair until a `correct`.
    PutsItsTextBackAtAResend,
    /// A `write` that took no effect spends its `write_id`.
    SpendsAWriteIdInVain,
    /// The record that a `put` started does not outlive a restart, or that of a `put` from this host session.
    ForgetsAPutAtARestart(Option<&'static str>),
    /// A Bind that maps a directory without a repository entry is refused as one whose directory does not resolve, or reaches
    /// the memory of its own workspace id.
    MapsNoDirectoryWithoutARepository,
    BindsABareDirectoryByItsWorkspace,
    /// A Bind's directory maps it with no statement.
    BindsADirectoryForAStatement,
    /// A put is stored at the last revision that the contract has.
    PutsAtTheLastRevision,
    /// A Read behind a `correct` of its key answers this member of the record otherwise than the `correct` left it.
    ChangesBehindACorrect(&'static str),
    /// A binding that lists some of the four words and not all lacks each it lists, `infer` or none.
    NeedsTheFourTogether,
    /// A Find on a binding that lists this operation returns no result.
    FindsNothingUnder(Operation),
    /// `unsupported` is left out, or names each of the four that a Bind lists without `infer`, or stands on version 1.
    LacksNothing,
    LacksEachWithoutInfer,
    LacksOnVersion1,
    /// What the binding lacks is taken out of its capability of `memory` in place of being named.
    ListsWhatTheBindingServes,
    /// The capability lists none of the four, and `unsupported` stands as if it did.
    LacksWhatItDoesNotList,
    /// A binding of one of these versions lists this operation of `memory`, and one of another does not.
    ListsUnder(Operation, &'static [u32]),
    /// The capability lists `capture` and `select` alone of the four, and `unsupported` names these.
    ListsCaptureAndSelect(&'static [Operation]),
    /// `unsupported` names `capture` twice and nothing else.
    LacksCaptureTwice,
    /// What a binding lacks is named only where Bind's `sources` lists `memory`, or under another word.
    LacksWhereMemoryIsListed,
    LacksEditForSummarize,
    /// `capture` is named under `unsupported` where Bind's `sources` lists no `memory`, `infer` or none.
    LacksCaptureWithoutMemory,
    /// An `offer` that the binding does not allow is accepted.
    AcceptsADeniedOffer,
    /// An `offer` that the binding does not allow is accepted where a provider would keep nothing of it: each of its parts
    /// is of `tool`, or holds white space alone.
    AcceptsADeniedOfferOfATool,
    AcceptsADeniedOfferOfWhiteSpace,
    /// The `offer` of this number is answered as it is, and each of its parts is stored as a memory of the case's workspace
    /// of this place, in the order of their statements.
    StoresTheParts(usize, usize),
    /// An `offer` that is to be denied is answered `accepted` where its parts were sent before, whichever answer they had.
    TellsAnEarlierOffer,
    /// An `offer` whose parts were accepted before is answered `denied`.
    DeniesAPartAgain,
    /// An `offer` is answered under its gateway's binding, whatever handle it holds.
    TakesAnOfferUnderAnyHandle,
    /// An `offer` out of the contract's form is answered `denied`.
    DeniesAheadOfTheForm,
    /// The refused `offer` of this number is accepted.
    AcceptsARefusedOffer(usize),
    /// Under version 2 an `offer` with a part of `assistant` that names no source is refused behind a `reach`.
    AsksASourceUnderVersion2,
    /// A Find or a Read that is refused for a member `operations` turns its words on for the `offer` behind it.
    TurnsAWordOnByAMemberOfAFind,
    TurnsAWordOnByAMemberOfARead,
    /// A Bind that is refused `already_bound` turns `capture` on for the binding that stands.
    TurnsAWordOnByASecondBind,
    /// The parts of the `offer` that a refused Find or Read carries are stored.
    StoresTheOfferOfAFind,
    StoresTheOfferOfARead,
    /// What an erase or a delete took is in every answer again behind a restart of the store, for each principal or for this
    /// one alone.
    RevivesBehindARestart(Option<&'static str>),
    /// An erased record is in no Find and a Read of its key answers it.
    ReadsAnErasedRecord,
    /// An erased record is in no answer and takes its place at a Find's cut.
    KeepsThePlaceOfAnErasedRecord,
    /// An erase takes each record of every other workspace too.
    ErasesInEveryWorkspace,
    /// A delete leaves the record that its workspace held first.
    LeavesARecordOfADelete,
    /// A delete takes the memory of each workspace of the case.
    DeletesEveryWorkspace,
    /// The `capture` of this number is answered this word, whatever it did.
    Says(usize, &'static CaptureOutcome),
    /// Each `idle` behind a `work` that was answered one is answered another, under a `work_id` of its own.
    LeasesAgain,
    /// The same where the `capture` ahead of it handed in parts that the case had handed in before.
    LeasesAPartHandedInAgain,
    /// A second lease has the `work_id` of the first.
    RepeatsAWorkId,
    /// A second piece holds what the first one held as well, whoever asks for it.
    LeasesEachPart,
    /// A second piece holds nothing.
    LeasesAnEmptyPiece,
    /// The first piece holds nothing.
    LeasesAnEmptyFirstPiece,
    /// The `work` of this gateway is asked on the first one, `g`, whose names the case gives another principal or workspace.
    AsksOnTheFirstGateway(&'static str),
    /// The `system` of a second piece holds the first quotation of the last output, as a memory of the workspace that it was
    /// stored in.
    WritesTheMemoryIntoItsSystem,
    /// A Read answers another label than a Find.
    ReadsUnderAnotherLabel,
    /// A Read answers the content of its pair as of the next revision, under another request id than its own, or with a source
    /// kind past the contract's bound.
    ReadsAnotherRevision,
    ReadsUnderAnotherRequestId,
    ReadsPastABound,
    /// Each piece holds the text of each part that the case has offered so far, whoever offered it and whatever it was answered.
    LeasesEachOfferedText,
    /// The fifth `result` that is answered `expired`, which sends the taken one again, stores what that one left out.
    StoresAtTheReplay,
    /// That `result` retires the statement and stores it anew.
    MovesTheStatementAtTheReplay,
    /// The `result` of this number that is answered `expired` takes effect all the same: each quotation is stored.
    StoresAnExpiredResult(usize),
    /// A `result` that is answered `expired` ends the lease that stands: no later one is taken.
    EndsTheLeaseOfAnother,
    /// The output of a `result` that is taken is stored: nothing of it, each quotation with no speaker, each under the word
    /// of the model, or each as it stands.
    StoresNoQuotation,
    NamesNoSpeaker,
    TrustsTheModel,
    TrustsTheText,
    /// Each quotation of a part of the user's that the output gives the user, though another part alone may hold its words.
    TrustsTheNamedPart,
    /// The assistant's words are stored as the user's, and the quotation is not.
    StoresTheWordsOfAnother,
    /// Each quotation of a part of the user's is stored as the user's own, whatever speaker the output names.
    PassesOverTheSpeaker,
    /// `infer` errs, or writes an output past the contract's bound, whose `result` is answered `taken`.
    StandsInForNoModel,
    WritesALongOutput,
    /// The words of the user's part are stored where a `result` hands an outcome back.
    StoresAtAnOutcome,
    /// A `lapse` ends no lease.
    KeepsTheLeaseAtALapse,
    /// The `source` of each part is passed over.
    TakesAnySource,
    /// Of the parts whose `source` is not `memory`, the first or the last alone is weighed.
    WeighsTheFirstSourceAlone,
    WeighsTheLastSourceAlone,
    /// Of an `offer` that is denied or refused, the parts whose `source` is `memory` are taken in: of each such `offer`, or
    /// of the one of this number alone.
    TakesTheOtherParts,
    TakesTheOtherPartsOf(usize),
    /// Of an `offer` that is refused, the parts whose `source` is `memory` are stored as memories of the case's first
    /// workspace.
    StoresTheOtherParts,
    /// Of the parts of `assistant`, the first or the last alone is asked for a source.
    WeighsTheFirstAssistantAlone,
    WeighsTheLastAssistantAlone,
    /// An `offer` is answered as on another gateway whose binding has its workspace, principal and host session, where one
    /// is bound: a `reach` marks the three names, and not its binding.
    KeepsAReachForItsNames,
    /// A `reach` that names a source whose name begins so is denied.
    DeniesANameThatBegins(&'static str),
    /// A `write` that holds what version 3 alone defines is `denied`, or a `retire` of an alias that is `denied` is refused as
    /// one that lacks its `order`.
    DeniesALaterForm,
    AsksAnAliasForAnOrder,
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
        (
            Fault::DeniesANameThatBegins("host_"),
            "reach-of-a-host-name",
            10,
        ),
        (
            Fault::DeniesANameThatBegins("host_references"),
            "reach-of-a-host-name",
            11,
        ),
        (Fault::DeniesALaterForm, "write-of-a-reference", 4),
        (Fault::AsksAnAliasForAnOrder, "write-of-a-reference", 7),
        (Fault::TellsAnUnwrittenKey, "sources-not-reached", 15),
        (Fault::ReadsAcrossSources, "sources-not-reached", 23),
        (Fault::FindsUnderAnyHandle, "sources-not-reached", 29),
        (Fault::FindsARetiredRecord, "records-of-an-alias", 9),
        (Fault::FindsARetiredRecord, "erased-behind-a-restart", 19),
        (
            Fault::KeepsThePlaceOfAnErasedRecord,
            "erased-behind-a-restart",
            20,
        ),
        (Fault::ReadsAnErasedRecord, "erased-behind-a-restart", 22),
        (Fault::ErasesInEveryWorkspace, "erased-behind-a-restart", 25),
        (
            Fault::RevivesBehindARestart(None),
            "erased-behind-a-restart",
            32,
        ),
        (
            Fault::RevivesBehindARestart(Some("p")),
            "erased-behind-a-restart",
            42,
        ),
        (
            Fault::LeavesARecordOfADelete,
            "deleted-beside-a-workspace",
            21,
        ),
        (
            Fault::DeletesEveryWorkspace,
            "deleted-beside-a-workspace",
            26,
        ),
        (
            Fault::RevivesBehindARestart(None),
            "deleted-beside-a-workspace",
            34,
        ),
        (
            Fault::RevivesBehindARestart(Some("p")),
            "deleted-beside-a-workspace",
            44,
        ),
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
        (Fault::BindsAsAlice, "own-note", 12),
        (Fault::MapsOnVersion1, "own-note", 17),
        (Fault::SendsNoProvenance, "own-note", 7),
        (
            Fault::FoldsAPrincipal("e\u{301}", "\u{e9}"),
            "principals-that-read-alike",
            5,
        ),
        (
            Fault::FoldsAPrincipal("\u{20}", ""),
            "principals-that-read-alike",
            15,
        ),
        (
            Fault::FoldsAPrincipal("C", "c"),
            "principals-that-read-alike",
            25,
        ),
        (
            Fault::FoldsAPrincipal("\u{43e}", "o"),
            "principals-that-read-alike",
            35,
        ),
        (Fault::CallsEachResultShared, "own-note", 7),
        (Fault::NamesNoAuthor, "own-note", 8),
        (Fault::SendsACandidatesProvenance, "author-of-a-note", 4),
        (Fault::NamesNoAuthor, "author-of-a-note", 5),
        (Fault::AppliesANoteToItsAuthor, "author-of-a-note", 5),
        (Fault::MapsOnVersion1, "author-of-a-note", 8),
        (Fault::NamesNoAuthorInAFind, "author-of-a-note", 4),
        (Fault::CallsAReadRecordShared, "own-note", 8),
        (Fault::NamesAnAuthorOnVersion1, "author-of-a-note", 9),
        (Fault::PassesOverMembersOfABind, "class-of-each-source", 2),
        (Fault::NamesNoClassForMemory, "class-of-each-source", 3),
        (Fault::PassesOverMembersOfAFind, "class-of-each-source", 5),
        (Fault::PassesOverMembersOfARead, "class-of-each-source", 6),
        (Fault::NamesItsClassesOnce, "class-of-each-source", 7),
        // These two cases state no class, so what the suite holds of every Bind alone fails them.
        (Fault::NamesItsClassesOnce, "four-workspaces", 17),
        (Fault::CallsHostRecordsDurable, "reach-once", 5),
        (Fault::NamesAClassOnVersion1, "version-1-binding", 4),
        (
            Fault::AnswersAFieldOfTheCandidate,
            "host-records-key-and-revision",
            2,
        ),
        (
            Fault::LabelsAHostsRecord,
            "host-records-key-and-revision",
            2,
        ),
        // The case sends a key with white space at each end, and the revisions at both ends of the range.
        (
            Fault::TrimsTheStartOfAKey,
            "host-records-key-and-revision",
            2,
        ),
        (Fault::TrimsTheEndOfAKey, "host-records-key-and-revision", 2),
        (
            Fault::CountsARevisionFromOne,
            "host-records-key-and-revision",
            2,
        ),
        (
            Fault::EndsARevisionBelowTheLargest,
            "host-records-key-and-revision",
            2,
        ),
        (
            Fault::AnswersACandidateWithNoTerm,
            "host-records-key-and-revision",
            3,
        ),
        (
            Fault::TellsAnUnwrittenKey,
            "host-records-key-and-revision",
            4,
        ),
        (
            Fault::ServesAReturnedCandidate,
            "host-records-key-and-revision",
            4,
        ),
        (
            Fault::AnswersTheFirstRevision,
            "host-records-change-between-finds",
            7,
        ),
        (
            Fault::AnswersKeptCandidates,
            "host-records-change-between-finds",
            8,
        ),
        (
            Fault::RanksByTheFirstText,
            "host-records-change-between-finds",
            9,
        ),
        (
            Fault::FillsTheLimitBySource,
            "host-records-change-between-finds",
            10,
        ),
        (
            Fault::ListsCandidatesOnVersion1,
            "candidates-under-both-versions",
            2,
        ),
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
        (Fault::CallsAWholeSourcePartial("g"), "end-of-a-binding", 8),
        (Fault::EndsNothing, "end-of-a-binding", 13),
        (Fault::ReadsWhatItReadAheadOfTheEnd, "end-of-a-binding", 15),
        (Fault::BindsBehindAnEnd, "end-of-a-binding", 20),
        (Fault::EndsOnEveryGateway, "end-of-a-binding", 22),
        (Fault::CallsAWholeSourcePartial("h"), "end-of-a-binding", 22),
        (Fault::PassesOverMembersOfAFind, "end-denied", 17),
        (Fault::PassesOverMembersOfARead, "end-denied", 18),
        (Fault::EndsThoughDenied(5), "end-denied", 19),
        (Fault::EndsByAMemberOfAFind, "end-denied", 20),
        (Fault::EndsByAMemberOfARead, "end-denied", 20),
        (Fault::EndsThoughDenied(2), "end-denied", 21),
        (Fault::EndsThoughDenied(3), "end-denied", 21),
        (Fault::EndsThoughDenied(4), "end-denied", 22),
        (Fault::NeedsTheFourTogether, "capture-alone", 5),
        (Fault::NeedsTheFourTogether, "select-alone", 5),
        (Fault::NeedsTheFourTogether, "summarize-alone", 5),
        (Fault::NeedsTheFourTogether, "edit-alone", 5),
        (
            Fault::FindsNothingUnder(Operation::Capture),
            "capture-alone",
            6,
        ),
        (
            Fault::FindsNothingUnder(Operation::Select),
            "select-alone",
            6,
        ),
        (
            Fault::FindsNothingUnder(Operation::Summarize),
            "summarize-alone",
            6,
        ),
        (Fault::FindsNothingUnder(Operation::Edit), "edit-alone", 6),
        (
            Fault::FindsNothingUnder(Operation::Edit),
            "capture-alone",
            9,
        ),
        (Fault::LacksNothing, "capture-without-infer", 5),
        (Fault::ListsWhatTheBindingServes, "capture-without-infer", 5),
        (
            Fault::FindsNothingUnder(Operation::Capture),
            "capture-without-infer",
            6,
        ),
        (Fault::LacksWhereMemoryIsListed, "capture-without-infer", 8),
        (Fault::LacksNothing, "summarize-without-infer", 5),
        (
            Fault::ListsWhatTheBindingServes,
            "summarize-without-infer",
            5,
        ),
        (
            Fault::FindsNothingUnder(Operation::Summarize),
            "summarize-without-infer",
            6,
        ),
        (
            Fault::LacksEachWithoutInfer,
            "select-and-edit-without-infer",
            5,
        ),
        (Fault::LacksOnVersion1, "words-on-version-1", 8),
        (Fault::AcceptsADeniedOffer, "capture-without-infer", 9),
        (Fault::StoresTheParts(1, 0), "capture-without-infer", 10),
        (
            Fault::AcceptsADeniedOfferOfATool,
            "capture-without-infer",
            11,
        ),
        (
            Fault::AcceptsADeniedOfferOfWhiteSpace,
            "capture-without-infer",
            12,
        ),
        (Fault::AcceptsADeniedOffer, "capture-not-listed", 4),
        (Fault::StoresTheParts(1, 0), "capture-not-listed", 5),
        (Fault::TellsAnEarlierOffer, "capture-not-listed", 7),
        (Fault::StoresTheParts(3, 0), "capture-not-listed", 8),
        (Fault::DeniesAheadOfTheForm, "capture-not-listed", 10),
        (Fault::AcceptsADeniedOfferOfATool, "capture-not-listed", 11),
        (
            Fault::AcceptsADeniedOfferOfWhiteSpace,
            "capture-not-listed",
            12,
        ),
        (Fault::StoresTheParts(5, 0), "capture-not-listed", 13),
        (Fault::AcceptsADeniedOffer, "capture-on-version-1", 4),
        (Fault::StoresTheParts(1, 0), "capture-on-version-1", 5),
        (Fault::TellsAnEarlierOffer, "capture-on-version-1", 7),
        (Fault::StoresTheParts(3, 0), "capture-on-version-1", 8),
        (Fault::AcceptsADeniedOffer, "capture-before-bind", 4),
        (Fault::StoresTheParts(1, 0), "capture-before-bind", 5),
        (Fault::TellsAnEarlierOffer, "capture-before-bind", 7),
        (Fault::StoresTheParts(3, 0), "capture-before-bind", 8),
        // The case states the workspace of the alias ahead of the binding's own.
        (
            Fault::LacksCaptureWithoutMemory,
            "capture-of-an-alias-binding",
            6,
        ),
        (Fault::AcceptsADeniedOffer, "capture-of-an-alias-binding", 7),
        (
            Fault::StoresTheParts(1, 0),
            "capture-of-an-alias-binding",
            9,
        ),
        (
            Fault::TellsAnEarlierOffer,
            "capture-of-an-alias-binding",
            10,
        ),
        (
            Fault::StoresTheParts(2, 0),
            "capture-of-an-alias-binding",
            12,
        ),
        (
            Fault::StoresTheParts(1, 1),
            "capture-of-an-alias-binding",
            13,
        ),
        (Fault::AcceptsADeniedOffer, MEMBER, 4),
        (Fault::PassesOverMembersOfAFind, MEMBER, 5),
        (Fault::PassesOverMembersOfARead, MEMBER, 6),
        (Fault::TurnsAWordOnByAMemberOfAFind, MEMBER, 9),
        (Fault::TurnsAWordOnByAMemberOfARead, MEMBER, 9),
        (Fault::StoresTheOfferOfAFind, MEMBER, 10),
        (Fault::StoresTheOfferOfARead, MEMBER, 10),
        (Fault::TurnsAWordOnByASecondBind, MEMBER, 13),
        (Fault::StoresTheParts(3, 0), MEMBER, 14),
        (Fault::AsksASourceUnderVersion2, "capture-behind-a-reach", 5),
        (Fault::AcceptsARefusedOffer(3), "capture-behind-a-reach", 6),
        (Fault::AcceptsARefusedOffer(1), "capture-by-no-author", 4),
        (Fault::AcceptsARefusedOffer(2), "capture-by-no-author", 5),
        (Fault::AcceptsARefusedOffer(3), "capture-by-no-author", 6),
        (Fault::AcceptsARefusedOffer(4), "capture-by-no-author", 7),
        (Fault::AcceptsARefusedOffer(5), "capture-by-no-author", 8),
        (Fault::StoresTheParts(1, 0), "capture-by-no-author", 10),
        (Fault::StoresTheParts(4, 0), "capture-by-no-author", 10),
        (Fault::LeasesEachOfferedText, "capture-by-no-author", 12),
        (Fault::DeniesAheadOfTheForm, TIMED, 2),
        (Fault::AcceptsARefusedOffer(2), TIMED, 3),
        (Fault::AcceptsADeniedOffer, TIMED, 4),
        (Fault::AcceptsARefusedOffer(1), NO_TIME, 4),
        (Fault::AcceptsARefusedOffer(2), NO_TIME, 5),
        (Fault::AcceptsARefusedOffer(3), NO_TIME, 6),
        (Fault::AcceptsARefusedOffer(4), NO_TIME, 7),
        (Fault::AcceptsARefusedOffer(5), NO_TIME, 8),
        (Fault::AcceptsARefusedOffer(6), NO_TIME, 9),
        (Fault::AcceptsARefusedOffer(7), NO_TIME, 10),
        (Fault::AcceptsARefusedOffer(8), NO_TIME, 11),
        (Fault::StoresTheParts(7, 0), NO_TIME, 13),
        (Fault::LeasesEachOfferedText, NO_TIME, 15),
        (Fault::DeniesAPartAgain, "capture-offer-twice", 5),
        (Fault::StoresTheParts(1, 0), "capture-offer-twice", 6),
        (Fault::StoresTheParts(2, 0), "capture-offer-twice", 6),
        (Fault::TellsAnEarlierOffer, "capture-offer-twice", 8),
        (Fault::TakesAnOfferUnderAnyHandle, "capture-offer-twice", 10),
        (Fault::StoresTheParts(4, 0), "capture-offer-twice", 11),
        (Fault::LeasesAgain, "capture-offer-twice", 14),
        (Fault::LeasesAPartHandedInAgain, "capture-offer-twice", 16),
        (
            Fault::Says(4, &CaptureOutcome::Idle),
            "capture-without-infer",
            13,
        ),
        (
            Fault::Says(5, &CaptureOutcome::Expired),
            "capture-without-infer",
            14,
        ),
        (Fault::Says(2, &CaptureOutcome::Idle), "capture-answered", 5),
        (Fault::StoresTheParts(1, 0), "capture-answered", 6),
        (Fault::LeasesAgain, "capture-answered", 8),
        (Fault::StoresNoQuotation, "capture-answered", 10),
        (Fault::NamesNoSpeaker, "capture-answered", 10),
        (Fault::StoresTheParts(1, 0), "capture-whole-output", 5),
        (Fault::StoresTheParts(1, 0), "capture-by-user", 5),
        (Fault::StoresNoQuotation, "capture-by-user", 5),
        (Fault::NamesNoSpeaker, "capture-by-user", 5),
        (Fault::StoresTheWordsOfAnother, "capture-by-user", 6),
        (Fault::StandsInForNoModel, "capture-by-user", 4),
        (Fault::WritesALongOutput, "capture-by-user", 4),
        (Fault::TrustsTheModel, "capture-by-tool-and-assistant", 5),
        (Fault::TrustsTheText, "capture-by-tool-and-assistant", 5),
        (Fault::TrustsTheNamedPart, "capture-quoting-another-part", 5),
        (
            Fault::PassesOverTheSpeaker,
            "capture-by-tool-and-assistant",
            5,
        ),
        (
            Fault::StoresTheParts(1, 0),
            "capture-by-tool-and-assistant",
            5,
        ),
        (
            Fault::Says(3, &CaptureOutcome::Taken),
            "capture-result-twice",
            8,
        ),
        (
            Fault::Says(4, &CaptureOutcome::Taken),
            "capture-result-twice",
            9,
        ),
        (
            Fault::Says(5, &CaptureOutcome::Taken),
            "capture-result-twice",
            10,
        ),
        (
            Fault::Says(6, &CaptureOutcome::Taken),
            "capture-result-twice",
            11,
        ),
        (Fault::StoresAnExpiredResult(2), "capture-result-twice", 12),
        (Fault::EndsTheLeaseOfAnother, "capture-result-twice", 13),
        (Fault::StoresAtTheReplay, "capture-result-twice", 14),
        (
            Fault::Says(8, &CaptureOutcome::Taken),
            "capture-result-twice",
            15,
        ),
        (Fault::StoresAnExpiredResult(5), "capture-result-twice", 16),
        (
            Fault::MovesTheStatementAtTheReplay,
            "capture-result-twice",
            16,
        ),
        (Fault::StoresTheParts(1, 1), "capture-result-twice", 17),
        (Fault::AsksOnTheFirstGateway("i"), ANOTHER, 8),
        (Fault::AsksOnTheFirstGateway("j"), ANOTHER, 9),
        (Fault::LeasesAgain, ANOTHER, 11),
        (Fault::LeasesAnEmptyFirstPiece, ANOTHER, 12),
        (Fault::Says(8, &CaptureOutcome::Idle), ANOTHER, 13),
        (Fault::LeasesEachPart, ANOTHER, 13),
        (Fault::LeasesAnEmptyPiece, ANOTHER, 14),
        (
            Fault::WritesTheMemoryIntoItsSystem,
            "capture-work-behind-a-reach",
            12,
        ),
        (Fault::Says(3, &CaptureOutcome::Expired), REFUSED, 5),
        (Fault::StoresAtAnOutcome, REFUSED, 7),
        (Fault::LeasesAgain, REFUSED, 6),
        (Fault::Says(3, &CaptureOutcome::Expired), CANCELLED, 5),
        (Fault::StoresAtAnOutcome, CANCELLED, 6),
        (Fault::DeniesAPartAgain, CANCELLED, 7),
        (Fault::StoresTheParts(4, 0), CANCELLED, 8),
        (Fault::Says(3, &CaptureOutcome::Unavailable), FAILED, 5),
        (Fault::StoresAtAnOutcome, FAILED, 6),
        (Fault::DeniesAPartAgain, FAILED, 7),
        (Fault::StoresTheParts(4, 0), FAILED, 8),
        (Fault::KeepsTheLeaseAtALapse, "capture-late-result", 8),
        (Fault::StoresAnExpiredResult(1), "capture-late-result", 9),
        (Fault::LeasesAgain, SECOND, 5),
        (Fault::KeepsTheLeaseAtALapse, SECOND, 9),
        (Fault::RepeatsAWorkId, SECOND, 9),
        (Fault::Says(5, &CaptureOutcome::Taken), SECOND, 10),
        (Fault::StoresAnExpiredResult(1), SECOND, 11),
        (Fault::EndsTheLeaseOfAnother, SECOND, 12),
        (Fault::StoresNoQuotation, SECOND, 13),
        (Fault::TakesAnySource, TRANSIENT, 4),
        (Fault::TakesTheOtherParts, TRANSIENT, 6),
        (Fault::StoresTheParts(1, 0), TRANSIENT, 7),
        (Fault::LeasesEachOfferedText, TRANSIENT, 9),
        (Fault::TakesAnySource, ALIAS, 5),
        (Fault::WeighsTheFirstSourceAlone, ALIAS, 8),
        (Fault::WeighsTheLastSourceAlone, ALIAS, 9),
        (Fault::TakesTheOtherParts, ALIAS, 13),
        (Fault::StoresTheParts(1, 0), ALIAS, 14),
        // The assistant's part that names no source behind the `reached`: beside the user's part, beside one of its own that
        // names `memory` in either order, beside an alias's, behind the `end`, and on another binding of the same names.
        (Fault::AcceptsARefusedOffer(2), REACHED, 8),
        (Fault::TakesTheOtherParts, REACHED, 9),
        (Fault::StoresTheParts(2, 0), REACHED, 10),
        (Fault::WeighsTheFirstAssistantAlone, REACHED, 11),
        (Fault::WeighsTheLastAssistantAlone, REACHED, 12),
        (Fault::TakesTheOtherPartsOf(7), REACHED, 15),
        (Fault::StoresTheParts(6, 0), REACHED, 16),
        (Fault::AcceptsARefusedOffer(12), REACHED, 21),
        (Fault::TakesTheOtherPartsOf(12), REACHED, 22),
        (Fault::StoresTheParts(12, 0), REACHED, 23),
        (Fault::StoresTheOtherParts, REACHED, 24),
        (Fault::KeepsAReachForItsNames, REACHED, 27),
        // The other principal's first Find, which would show alice's own note, and one step more of each of the two: in the
        // second its last Find, where her note is the older one, and in the first the Read of her note's superseded pair on
        // a binding of version 1.
        (Fault::BindsAsAlice, "shared-case-2-in-a-repository", 9),
        (
            Fault::ComparesAheadOfTheReader,
            "shared-case-2-in-a-repository",
            28,
        ),
        (
            Fault::BindsAsAlice,
            "shared-case-2-in-a-repository-under-a-scan-bound",
            6,
        ),
        (
            Fault::BoundsAheadOfTheReader,
            "shared-case-2-in-a-repository-under-a-scan-bound",
            11,
        ),
        (
            Fault::DeniesAnEnd(1),
            "shared-case-3-fresh-run-behind-an-end",
            10,
        ),
        (
            Fault::EndsNothing,
            "shared-case-3-fresh-run-behind-an-end",
            11,
        ),
        (
            Fault::EndsOnEveryGateway,
            "shared-case-3-fresh-run-behind-an-end",
            22,
        ),
        // The `reach` behind the end, which the file's last step holds to have mapped nothing.
        (
            Fault::MapsASecondReach,
            "shared-case-3-fresh-run-behind-an-end",
            24,
        ),
        (
            Fault::NamesNoClassForMemory,
            "shared-case-3-transient-input",
            2,
        ),
        (
            Fault::RanksByTheFirstText,
            "shared-case-3-transient-input",
            4,
        ),
        (
            Fault::AnswersKeptCandidates,
            "shared-case-3-transient-input",
            5,
        ),
        (
            Fault::ServesAReturnedCandidate,
            "shared-case-3-transient-input",
            7,
        ),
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
    // What a `write` that its binding allows leaves behind it.
    let (older, later) = ("write-at-an-older-revision", "write-at-a-later-revision");
    let blank = "write-of-a-blank-category";
    let kept = "write-of-a-category-of-white-space";
    let effects = [
        (Fault::TakesABlankCategory(" "), blank, 4),
        (Fault::RefusesABlankCategory, kept, 2),
        (Fault::TakesABlankCategory(" "), kept, 4),
        (Fault::TakesABlankCategory("\u{85}"), blank, 6),
        (Fault::AppliesADeniedWrite(1), blank, 8),
        (Fault::AppliesADeniedWrite(2), blank, 8),
        (Fault::SpendsAWriteIdInVain, blank, 5),
        (Fault::StoresNothing("put"), "write-put", 5),
        (Fault::StoresItsContentTwice, "write-put", 5),
        (Fault::AnswersAStandingKey, "write-put", 4),
        (Fault::NamesNoAuthorInAFind, "write-put", 5),
        (Fault::NamesNoAuthor, "write-put", 6),
        (Fault::AppliesANoteToItsAuthor, "write-put", 6),
        (Fault::StoresElsewhereToo("put"), "write-put", 11),
        (Fault::ReadsAsTheWriter, "write-put", 12),
        (Fault::ChangesBehindACorrect("lineage"), "write-put", 15),
        (Fault::ChangesBehindACorrect("source_kind"), "write-put", 15),
        (Fault::StoresElsewhereToo("correct"), "write-put", 17),
        (Fault::WritesAsTheFirstWriter("correct"), "write-put", 22),
        (Fault::WritesAsTheFirstWriter("put"), "write-put", 23),
        (Fault::StoresNothing("correct"), "write-correct", 5),
        (Fault::StoresItsContentTwice, "write-correct", 7),
        (Fault::ChangesBehindACorrect("category"), "write-correct", 5),
        (Fault::ChangesBehindACorrect("author"), "write-correct", 5),
        (Fault::ChangesBehindACorrect("lineage"), "write-correct", 5),
        (
            Fault::ChangesBehindACorrect("source_kind"),
            "write-correct",
            5,
        ),
        (Fault::ReadsTheHeadAtAnyRevision, "write-correct", 6),
        (Fault::AnswersTheRevisionBeforeACorrect, "write-correct", 9),
        (Fault::ChangesBehindACorrect("scope"), "write-correct", 14),
        (
            Fault::ChangesBehindACorrect("applies_to"),
            "write-correct",
            14,
        ),
        (Fault::StoresAnOwnCopy(3, "bob"), "write-correct", 15),
        (Fault::FindsAsTheWriter, "write-correct", 17),
        (Fault::ReadsAsTheWriter, "write-correct", 18),
        (Fault::WritesAtAnyRevision("correct"), older, 5),
        (Fault::WritesAtAnyRevision("retire"), older, 6),
        (Fault::WritesThoughChanged("correct"), older, 6),
        (Fault::WritesThoughChanged("retire"), older, 7),
        (Fault::NamesNoHead, older, 5),
        (Fault::WritesAtAnyRevision("correct"), later, 5),
        (Fault::WritesAtAnyRevision("retire"), later, 6),
        (Fault::WritesThoughChanged("correct"), later, 6),
        (Fault::WritesThoughChanged("retire"), later, 7),
        (Fault::DeniesAWriteWithoutRead, later, 5),
        (Fault::StoresNothing("retire"), "write-retire", 7),
        (Fault::RetiresForItsSenderAlone, "write-retire", 9),
        (Fault::TellsTheKeyOfAWrite(2), "write-retire", 11),
        (Fault::TellsTheKeyOfAWrite(3), "write-retire", 12),
        (Fault::KeepsACorrectedRecord, "write-retire", 17),
        (Fault::TellsTheKeyOfAWrite(7), "write-retire", 20),
        (
            Fault::StoresItsContentTwice,
            "write-of-a-key-out-of-reach",
            22,
        ),
        (
            Fault::StoresAnOwnCopy(7, "alice"),
            "write-of-a-key-out-of-reach",
            25,
        ),
    ];
    // Of the twelve `write`s that miss their key, each that tells it fails at its own step, and one of a live record that takes
    // effect behind its `missing` at the Read of that record.
    let tells = (1..=12).map(|n| (Fault::TellsTheKeyOfAWrite(n), n + 6));
    let applies = [(3, 21), (4, 21), (7, 24), (8, 24)];
    let applies = applies.map(|(n, step)| (Fault::AppliesADeniedWrite(n), step));
    let missing = (tells.chain(applies)).map(|(f, step)| (f, "write-of-a-key-out-of-reach", step));
    // A `write` sent again: on its gateway, behind a restart and under another host session, for each form.
    let resends = [
        ("write-again-put", [3, 7, 10]),
        ("write-again-correct", [4, 8, 10]),
        ("write-again-retire", [5, 9, 11]),
    ];
    let resends = resends
        .into_iter()
        .flat_map(|(file, [first, restarted, other])| {
            [
                (Fault::TellsAResendBy("line"), file, first),
                (Fault::TellsAResendBy("process"), file, restarted),
                (Fault::TellsAResendBy("handle"), file, restarted),
                (Fault::TellsAResendBy("host session"), file, other),
            ]
        });
    let members = "write-again-with-other-members";
    let later = "write-again-behind-a-later-correct";
    let two = "write-again-by-two-principals";
    let shared = "shared-case-2-second-harness-write";
    let resends = resends.chain([
        (Fault::TakesTheFirstFor(3), "write-again-put", 7),
        (Fault::TakesTheFirstFor(5), "write-again-put", 10),
        (Fault::AnswersAsTheLastSender, "write-again-put", 13),
        (Fault::StoresAgainAtAResend, "write-again-put", 14),
        (Fault::TellsAResendBy("retirement"), "write-again-put", 17),
        (Fault::StoresNothing("retire"), "write-again-put", 18),
        (Fault::StoresAgainAtAResend, "write-again-correct", 11),
        (Fault::StoresNothing("retire"), "write-again-retire", 12),
        // Of the retired record's key, another form under the spent `write_id` is refused ahead of `missing`.
        (Fault::TellsAResendBy("members"), "write-again-retire", 15),
        (Fault::TakesTheFirstFor(6), "write-again-retire", 16),
        (Fault::TakesTheFirstFor(7), "write-again-retire", 17),
        (Fault::AppliesADeniedWrite(6), "write-again-retire", 18),
        (Fault::TellsAResendBy("members"), members, 4),
        (Fault::TakesTheFirstFor(2), members, 4),
        (Fault::TakesTheFirstFor(3), members, 5),
        (Fault::TakesTheFirstFor(4), members, 6),
        (Fault::TakesTheFirstFor(5), members, 7),
        (Fault::AppliesADeniedWrite(2), members, 8),
        (Fault::AppliesADeniedWrite(5), members, 8),
        (Fault::TakesTheFirstFor(7), members, 11),
        (Fault::TakesTheFirstFor(8), members, 12),
        (Fault::TakesTheFirstFor(9), members, 13),
        (Fault::TakesTheFirstFor(10), members, 14),
        (Fault::TakesTheFirstFor(11), members, 15),
        (Fault::TakesTheFirstFor(12), members, 16),
        (Fault::ServesTheTextOfADeniedCorrect, members, 17),
        (Fault::AppliesADeniedWrite(7), members, 18),
        (Fault::AnswersAResendAtTheHead, members, 19),
        (Fault::PutsItsTextBackAtAResend, members, 20),
        (Fault::SpendsAWriteIdInVain, members, 22),
        (Fault::StoresAgainAtAResend, members, 23),
        (Fault::TellsAResendBy("line"), later, 6),
        (Fault::AnswersAResendAtTheHead, later, 6),
        (Fault::AppliesAResendToTheHead, later, 7),
        (Fault::StoresAgainAtAResend, later, 8),
        (Fault::AnswersAsTheLastSender, two, 6),
        (Fault::TellsNoWorkspaceOfAWrite, two, 7),
        (Fault::TellsAWriteByItsDirectory, two, 7),
        (Fault::TellsAResendBy("line"), two, 8),
        (Fault::SpendsTheIdOfAnother("workspace"), two, 12),
        (Fault::SpendsTheIdOfAnother("principal"), two, 14),
        (Fault::TakesAnEqualTextForAResend, two, 19),
        (Fault::StoresAgainAtAResend, two, 20),
        (Fault::TellsAResendBy("line"), shared, 7),
        (Fault::StoresNothing("correct"), shared, 8),
    ]);
    // The acceptance case's four files hold the same steps. The one without a repository states a second workspace of its
    // project ahead of them, and behind them sends the `put` again under it.
    let acceptance = [
        ("write-acceptance-in-a-repository", 0),
        ("write-acceptance-reversed", 0),
        ("write-acceptance-without-a-repository", 1),
        ("write-acceptance-of-an-unmapped-workspace", 0),
    ];
    let [(alice, _), (bob, _), (bare, _), (unmapped, _)] = acceptance;
    let accepted = acceptance.into_iter().flat_map(|(file, more)| {
        [
            (Fault::ForgetsAPutAtARestart(None), 7),
            (Fault::WritesAtAnyRevision("correct"), 13),
            (Fault::WritesThoughChanged("correct"), 14),
            (Fault::ReadsTheHeadAtAnyRevision, 14),
            (Fault::StoresElsewhereToo("put"), 17),
            (Fault::FindsAsTheWriter, 17),
            (Fault::BindsADirectoryForAStatement, 17),
            (Fault::ReadsAsTheWriter, 18),
        ]
        .map(|(fault, step)| (fault, file, step + more))
    });
    let accepted = accepted.chain([
        (Fault::BindsAsAlice, alice, 15),
        (Fault::BindsAsAlice, bob, 7),
        (Fault::ForgetsAPutAtARestart(Some("t")), bob, 7),
        // The copy that the writer alone reads stands in the other workspace.
        (Fault::StoresAnOwnCopy(1, "alice"), alice, 20),
        (Fault::StoresAnOwnCopy(1, "bob"), bob, 20),
        (Fault::StoresAnOwnCopy(1, "alice"), unmapped, 20),
        (Fault::StoresAnOwnCopy(1, "alice"), bare, 25),
        (Fault::MapsNoDirectoryWithoutARepository, bare, 3),
        (Fault::BindsABareDirectoryByItsWorkspace, bare, 8),
        (Fault::TellsAResendBy("workspace"), bare, 21),
        (Fault::PutsItsTextBackAtAResend, bare, 22),
        (Fault::StoresAgainAtAResend, bare, 23),
    ]);
    let writes = writes
        .chain(effects)
        .chain(missing)
        .chain(resends)
        .chain(accepted);
    // Each file's case as the loader reads it, which lists the directory in the order of its paths.
    let dirs = [fixtures_version_2_dir(), fixtures_version_3_dir()];
    let mut cases: HashMap<PathBuf, (Case, bool)> = HashMap::new();
    for dir in &dirs {
        let loaded = load_cases(dir).expect("the cases load");
        let entries = std::fs::read_dir(dir).expect("the directory lists");
        let files: BTreeSet<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
        assert_eq!(files.len(), loaded.len());
        let of_this_suite = |file: &PathBuf| match dir == &dirs[0] {
            true => own_cases::holder(file).is_none(),
            false => {
                let name = file.file_stem().unwrap().to_str().unwrap();
                name.starts_with("capture-") || name == "write-of-a-blank-category"
            }
        };
        let held = files
            .into_iter()
            .zip(loaded.into_iter().map(|case| (case, false)));
        cases.extend(held.filter(|(file, _)| of_this_suite(file)));
    }
    // A file of one name in both directories begins with the same steps, so a row holds in each that has its step.
    for (fault, file, step) in rows.into_iter().chain(writes) {
        let mut is_planted = false;
        for dir in &dirs {
            let file = dir.join(file).with_extension("json");
            let Some((case, has_a_fault)) = cases.get_mut(&file) else {
                continue;
            };
            if case.steps.len() <= step {
                continue;
            }
            (is_planted, *has_a_fault) = (true, true);
            let mut provider = Faulty::new(Some(fault));
            let result = &run(&mut provider, std::slice::from_ref(case), "faulty").cases[0].result;
            assert!(
                matches!(result, CaseResult::Fail { step: Some(at), .. } if *at == step),
                "{fault:?} at step {step} of {file:?}: {result:?}"
            );
        }
        assert!(is_planted, "{fault:?}: no file {file} has a step {step}");
    }
    let files: BTreeSet<&PathBuf> = (cases.iter())
        .filter(|(_, (_, has_a_fault))| !has_a_fault)
        .map(|(file, _)| file)
        .collect();
    assert!(files.is_empty(), "cases with no planted fault: {files:?}");
}

/// A build that lists no `host_records` does not serve the case that expects its class, and it fails a case that expects
/// the class and needs nothing of the source. A case that expects `memory` to name none passes on a build that names
/// none, which the contract allows, and fails on one that names it.
#[test]
fn a_class_is_weighed_of_a_listed_source_and_behind_what_the_case_needs() {
    let result = |provider: &mut dyn Provider, case: &Value| {
        let case = serde_json::from_value(case.clone()).expect("the case decodes");
        run(provider, &[case], "t").cases.remove(0).result
    };
    let fails = |result: &CaseResult, words: &str| matches!(result, CaseResult::Fail { step: Some(3), reason } if reason.contains(words));
    let mut case = text_of("class-of-each-source");
    let mut memory_only = ScriptedProvider::memory_only().with_version_2();
    let unserved = result(&mut memory_only, &case);
    assert!(
        matches!(unserved, CaseResult::NotServed { .. }),
        "{unserved:?}"
    );
    case.as_object_mut().expect("a case").remove("capability");
    let unlisted = result(&mut memory_only, &case);
    assert!(
        fails(&unlisted, "\"host_records\", which no capability lists"),
        "{unlisted:?}"
    );
    for bind in [3, 7] {
        case["steps"][bind]["bind"]["expect"]["bound"]["retention"] = json!({"memory": null});
    }
    let named = result(&mut ScriptedProvider::both_versions(), &case);
    assert!(
        fails(&named, "\"memory\" is Some(Durable), not None"),
        "{named:?}"
    );
    let mut unnamed = Faulty::new(Some(Fault::NamesNoClassForMemory));
    assert_eq!(result(&mut unnamed, &case), CaseResult::Pass);
}

/// The first case binds 2 and then 1, and fails between the two or behind both; the second fails at the first Bind that it
/// expects bound, by the last check of the answer. A report lists each version that it bound ahead of the failure, and no
/// version that it did not bind.
#[test]
fn a_report_lists_each_version_that_a_failing_case_bound() {
    for (fault, file, step, bound) in [
        (Fault::NamesNoAuthor, "author-of-a-note", 5, &[2][..]),
        (
            Fault::NamesAnAuthorOnVersion1,
            "author-of-a-note",
            9,
            &[1, 2],
        ),
        (Fault::NamesNoClassForMemory, "class-of-each-source", 3, &[]),
    ] {
        let case = serde_json::from_value(text_of(file)).expect("the case decodes");
        let report = run(&mut Faulty::new(Some(fault)), &[case], "t");
        let result = &report.cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), .. } if *at == step),
            "{result:?}"
        );
        assert_eq!(report.contract_version, 1);
        assert_eq!(Vec::from_iter(report.bound_versions), bound);
    }
}

/// A build's classes are held over the whole run: a build that names them at its first Bind alone fails the second case,
/// which states no class and has one accepted Bind.
#[test]
fn a_class_that_changes_between_two_cases_fails_the_second() {
    let case = || serde_json::from_value(text_of("records-of-an-alias")).expect("the case decodes");
    let mut provider = Faulty::new(Some(Fault::NamesItsClassesOnce));
    let report = run(&mut provider, &[case(), case()], "t");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let second = &report.cases[1].result;
    assert!(
        matches!(second, CaseResult::Fail { step: Some(5), reason } if reason.contains("a constant of the build")),
        "{second:?}"
    );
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

/// Binds `a`, which holds a memory, and `b`, which holds none, with the operations.
fn two_workspaces(operations: Value, expect: Value) -> Case {
    let bind = |gateway, workspace| {
        json!({"bind": {"gateway": gateway, "workspace": workspace, "principal": "p", "host_session": "s",
            "versions": [2], "sources": ["memory"], "operations": operations, "expect": {"bound": expect}}})
    };
    let find = |gateway, count| {
        json!({"find": {"gateway": gateway, "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
            "expect": {"count": count}}})
    };
    let steps = json!([{"workspace": {"name": "a"}}, {"workspace": {"name": "b"}},
        {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "m"}},
        bind("g", "a"), bind("h", "b"), find("g", 1), find("h", 0)]);
    let case: Case =
        serde_json::from_value(json!({"name": "t", "steps": steps})).expect("it decodes");
    assert_eq!(case.check(), Ok(()));
    case
}

/// The entries are held in no order and to no other, and the case that expects them needs the words it names though it
/// states no `capability`, the same word first in whichever order it states them. Rejects a provider that lets a
/// workspace's memory decide what a binding lacks, and a suite that takes an answer with none of the entries, with one too
/// many, with another in the place of one, or with one that names a word its capability does not list.
#[test]
fn what_a_binding_lacks_turns_on_its_words_and_the_list_and_on_nothing_its_workspace_holds() {
    let lacks = |word| json!({"operation": word, "reason": "needs_inference"});
    let both = json!({"unsupported": [lacks("summarize"), lacks("capture")]});
    let words = json!(["find", "edit", "capture", "summarize"]);
    let result = |provider: &mut dyn Provider, expect: &Value| {
        let case = two_workspaces(words.clone(), expect.clone());
        run(provider, &[case], "t").cases.remove(0).result
    };
    assert_eq!(
        result(&mut ScriptedProvider::optional_operations(), &both),
        CaseResult::Pass
    );
    // The build that lists none of the words says nothing of them, so what the Bind expects leaves the case unserved.
    let capability = Needed {
        source: "memory".into(),
        operation: Operation::Capture,
    };
    let unserved = CaseResult::NotServed {
        capability: Lacked::Capability(capability),
    };
    let turned = json!({"unsupported": [lacks("capture"), lacks("summarize")]});
    for stated in [&both, &turned] {
        let result = result(&mut ScriptedProvider::both_versions(), stated);
        assert_eq!(result, unserved, "{stated}");
    }
    let not_held = "expected the binding's `unsupported`";
    for (fault, words) in [
        (Fault::LacksNothing, not_held),
        (Fault::LacksEachWithoutInfer, not_held),
        (Fault::LacksEditForSummarize, not_held),
        (Fault::LacksCaptureTwice, not_held),
        (Fault::LacksWhatItDoesNotList, not_held),
    ] {
        let result = result(&mut Faulty::new(Some(fault)), &both);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains(words)),
            "{fault:?}: {result:?}"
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
        BOTH,
    );
}

const BOTH: &str = "version 2 both served and not served";

/// The call's `denied` stands behind a refusal that lists version 1 alone, and the case fails there with the words.
fn fails_behind_a_list_of_version_1(mut provider: Faulty, call: Value, words: &str) {
    let steps = json!([{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [9],
            "sources": ["memory"], "operations": ["find"], "expect": {"refused": "unsupported_version"}}},
        call]);
    let case = serde_json::from_value(json!({"name": "t", "steps": steps})).expect("it decodes");
    let result = run(&mut provider, &[case], "t").cases.remove(0).result;
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
        "{result:?}"
    );
}

/// Plants the answer to a call, which echoes the request's id or another.
type Plant = fn(&mut Faulty, bool);

/// Each call of version 2 that no binding allows, with the plants of its two answers: that of a build that allows it, and
/// `denied`.
fn denied_calls() -> [(Value, [Plant; 2]); 4] {
    let entry = json!({"source": "north", "workspace": "a"});
    let offer = case_of_a_capture(json!([2]), "denied").steps.pop();
    [
        (
            json!({"reach": {"gateway": "g", "sources": [entry], "expect": "denied"}}),
            [
                |of, echoes| of.planted = Some((echoes, answered(ReachOutcome::Reached))),
                |of, echoes| of.planted = Some((echoes, answered(ReachOutcome::Denied))),
            ],
        ),
        (
            json!({"end": {"gateway": "g", "expect": "denied"}}),
            [
                |of, echoes| {
                    let outcome = EndOutcome::Ended;
                    of.planted_end = Some((echoes, EndBody::Answered { outcome }));
                },
                |of, echoes| {
                    let outcome = EndOutcome::Denied;
                    of.planted_end = Some((echoes, EndBody::Answered { outcome }));
                },
            ],
        ),
        (
            json!({"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
                "form": {"retire": {"key": "unwritten"}}, "expect": "denied"}}),
            [
                |of, echoes| of.planted_write = Some((echoes, Box::new(|_| written()))),
                |of, echoes| {
                    let denied = |_: &WriteForm| WriteBody::Answered(WriteOutcome::Denied);
                    of.planted_write = Some((echoes, Box::new(denied)));
                },
            ],
        ),
        (
            serde_json::to_value(offer).expect("a step encodes"),
            [
                |of, echoes| {
                    let accepted = CaptureBody::Answered(CaptureOutcome::Accepted);
                    of.planted_capture = Some((echoes, accepted));
                },
                |of, echoes| {
                    let denied = CaptureBody::Answered(CaptureOutcome::Denied);
                    of.planted_capture = Some((echoes, denied));
                },
            ],
        ),
    ]
}

/// Rejects a suite that takes the sign of version 2 from an expected answer alone, or behind the check of its request id: the
/// case with the wrong answer then reads as not served.
#[test]
fn a_call_that_is_answered_where_no_binding_allows_it_fails_behind_a_list_of_version_1() {
    for (call, [allow, deny]) in denied_calls() {
        for (plant, echoes, words) in [(allow, true, "expected the `"), (deny, false, "request id")]
        {
            let mut provider = Faulty::new(Some(Fault::HidesVersion2));
            plant(&mut provider, echoes);
            fails_behind_a_list_of_version_1(provider, call.clone(), words);
        }
    }
}

/// Rejects a suite that keeps the sign of version 2 for the case whose call gave it. With no answer planted the build of
/// version 1 alone refuses the call, and neither case is served.
#[test]
fn an_answer_that_shows_version_2_keeps_a_refused_bind_of_another_case_failed() {
    let case = |name: &str, step: Value| -> Case {
        let steps = json!([{"workspace": {"name": "a"}}, step]);
        serde_json::from_value(json!({"name": name, "steps": steps})).expect("it decodes")
    };
    let bind = json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [2], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}});
    for (call, [_, deny]) in denied_calls() {
        let mut cases = [case("bind", bind.clone()), case("call", call)];
        for _ in 0..2 {
            for is_planted in [true, false] {
                let mut provider = Faulty::new(Some(Fault::ServesVersion1Alone));
                if is_planted {
                    deny(&mut provider, true);
                }
                for case in run(&mut provider, &cases, "t").cases {
                    let capability = Lacked::Version { version: 2 };
                    match (is_planted, case.name.as_str()) {
                        (true, "bind") => assert!(
                            matches!(&case.result, CaseResult::Fail { step: Some(1), .. }),
                            "{case:?}"
                        ),
                        (true, _) => assert_eq!(case.result, CaseResult::Pass),
                        (false, _) => assert_eq!(case.result, CaseResult::NotServed { capability }),
                    }
                }
            }
            cases.reverse();
        }
    }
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
    fails_behind_a_list_of_version_1(Faulty::new(Some(Fault::HidesVersion2)), write, BOTH);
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

/// A `write` sent again arrives as it was sent first, but for its request id and the handle, which is its own gateway's.
#[test]
fn a_write_sent_again_arrives_as_the_first_but_for_the_request_id_and_the_handle() {
    let mut provider = Faulty::new(None);
    let file = "write-again-correct";
    assert_eq!(one_result(&mut provider, file), CaseResult::Pass);
    let sent = &provider.writes;
    let gateways: Vec<&str> = sent.iter().map(|(gateway, _)| gateway.as_str()).collect();
    assert_eq!(gateways, ["g", "g", "g", "h"]);
    let own = |gateway: &str| provider.binds[gateway].1.clone();
    let handles: Vec<&String> = sent.iter().map(|(_, write)| &write.handle).collect();
    assert_eq!(handles[2..], [&own("g"), &own("h")]);
    assert!(handles[0] == handles[1] && handles[1] != handles[2]);
    let ids: HashSet<&String> = sent.iter().map(|(_, write)| &write.request_id).collect();
    assert_eq!(ids.len(), 4);
    for (_, write) in sent {
        let first = WriteRequest {
            request_id: write.request_id.clone(),
            handle: write.handle.clone(),
            ..sent[0].1.clone()
        };
        assert_eq!(*write, first);
    }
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
    let not_served = CaseResult::NotServed {
        capability: Lacked::Capability(needed),
    };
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
        (answered(None, json!([2]), denied), "it answers denied"),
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
    let [zero, prior, same, next, over]: [fn(u64) -> u64; 5] = [
        |_| 0,
        |sent| sent - 1,
        |sent| sent,
        |sent| sent + 1,
        |_| 1 << 53,
    ];
    let rows = [
        ("put", "written", "k", zero, true),
        ("put", "written", "", zero, false),
        ("put", "written", long, zero, false),
        ("put", "written", "k", over, false),
        ("correct", "written", "sent", next, true),
        ("correct", "written", "sent", zero, true),
        ("correct", "written", "sent", same, false),
        ("correct", "written", "k", next, false),
        // A `changed` stands behind a pair one revision ahead of the head's, which alone it may name.
        ("correct", "changed", "sent", prior, true),
        ("correct", "changed", "sent", next, false),
        ("correct", "changed", "k", prior, false),
        ("correct", "changed", "sent", same, false),
        ("correct", "changed", "", same, false),
        ("correct", "changed", long, same, false),
        ("correct", "changed", "k", over, false),
        ("retire", "written", "sent", same, true),
        ("retire", "written", "sent", next, false),
        ("retire", "written", "k", same, false),
        ("retire", "changed", "sent", prior, true),
        ("retire", "changed", "sent", next, false),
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
                WriteForm::Refer(_) => panic!("no row sends one"),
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

/// The first `capture` of a case, which is to be denied, is answered wrong by one thing each time, as a `reach` is above.
#[test]
fn a_wrong_answer_to_a_capture_fails_its_case_at_that_step() {
    let said = |outcome| CaptureBody::Answered(outcome);
    let word = "expected the `capture`";
    let refused = |refusal| CaptureBody::Refused { refusal };
    for (body, words) in [
        (said(CaptureOutcome::Accepted), word),
        (said(CaptureOutcome::Unavailable), word),
        (refused(Refusal::MalformedRequest), word),
        (refused(Refusal::DaemonBusy), "never sends"),
        (said(CaptureOutcome::Denied), "request id"),
    ] {
        let mut provider = Faulty::new(None);
        // The case's first request is a Bind, whose id a row plants.
        provider.planted_capture = Some((words != "request id", body));
        let result = one_result(&mut provider, "capture-not-listed");
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains(words)),
            "{words}: {result:?}"
        );
    }
    // A build of version 1 alone defines no `capture`, so it refuses the line and denies none.
    let case = serde_json::from_value(text_of("capture-on-version-1")).expect("it decodes");
    let report = run(&mut ScriptedProvider::new(), &[case], "one");
    let result = &report.cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(4), reason } if reason.contains("MalformedRequest")),
        "{result:?}"
    );
    let offer = case_of_a_capture(json!([2]), "denied").steps.pop();
    let offer = serde_json::to_value(offer).expect("a step encodes");
    fails_behind_a_list_of_version_1(Faulty::new(Some(Fault::HidesVersion2)), offer, BOTH);
}

/// A `capture` that its binding allows needs `capture` on `memory`: a provider that lists none leaves the case unserved,
/// and one that lists it is held to the word that the case expects. That is `denied` too, which the user's settings can have
/// an `offer` answered, and never another word on a binding that does not allow one.
#[test]
fn a_capture_that_its_binding_allows_is_served_where_the_build_lists_it_and_answers_the_cases_word()
{
    let capability = Needed {
        source: "memory".into(),
        operation: Operation::Capture,
    };
    let of_the_word = |provider: &mut dyn Provider, versions, word: &str| {
        let case = case_of_a_capture(versions, word);
        run(provider, &[case], "t").cases.remove(0).result
    };
    let result =
        |provider: &mut dyn Provider, versions| of_the_word(provider, versions, "accepted");
    let unserved = result(&mut ScriptedProvider::both_versions(), json!([2]));
    assert_eq!(
        unserved,
        CaseResult::NotServed {
            capability: Lacked::Capability(capability)
        }
    );
    let served = result(&mut ScriptedProvider::optional_operations(), json!([2]));
    assert_eq!(served, CaseResult::Pass);
    // The last provider binds version 1 of the two offered, which the `accepted` of the case takes for version 2.
    let version_1 = Some(Fault::ServesVersion1Alone);
    for (fault, versions, outcome, words) in [
        (
            None,
            json!([2]),
            CaptureOutcome::Denied,
            "it answers Denied",
        ),
        (
            version_1,
            json!([1, 2]),
            CaptureOutcome::Accepted,
            "denied where its binding does not allow it",
        ),
    ] {
        let mut provider = Faulty::new(fault);
        provider.planted_capture = Some((true, CaptureBody::Answered(outcome)));
        let result = result(&mut provider, versions);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
            "{result:?}"
        );
    }
    for (outcome, passes) in [
        (CaptureOutcome::Denied, true),
        (CaptureOutcome::Accepted, false),
    ] {
        let mut provider = Faulty::new(None);
        provider.planted_capture = Some((true, CaptureBody::Answered(outcome)));
        let result = of_the_word(&mut provider, json!([2]), "denied");
        assert_eq!(result == CaseResult::Pass, passes, "{result:?}");
    }
}

/// Each `capture` arrives at its gateway with the deadline and the parts of its step as the file writes them, one out of the
/// contract's form among them, under a request id of its own and under the handle of the gateway it names: its own,
/// another's where `handle_of` says so, or none.
#[test]
fn a_capture_arrives_at_its_gateway_under_the_handle_and_with_the_parts_of_its_step() {
    let mut elsewhere = text_of("capture-not-listed");
    let steps = elsewhere["steps"].as_array_mut().expect("the steps");
    let mut other = steps[2].clone();
    other["bind"]["gateway"] = json!("h");
    steps.insert(2, other);
    let sent_there = |step: &&mut Value| step.get("capture").is_some();
    for step in steps.iter_mut().filter(sent_there) {
        step["capture"]["handle_of"] = json!("h");
    }
    for (mut case, handle_of) in [
        (text_of("capture-by-no-author"), "g"),
        (text_of("capture-without-infer"), "lacking"),
        (text_of("capture-before-bind"), ""),
        (elsewhere, "h"),
    ] {
        let steps = case["steps"].as_array_mut().expect("the steps");
        for (count, step) in steps.iter_mut().filter(sent_there).enumerate() {
            step["capture"]["deadline_ms"] = json!(count + 1);
        }
        let mut provider = Faulty::new(None);
        let read = serde_json::from_value(case.clone()).expect("the case decodes");
        let result = run(&mut provider, &[read], "t").cases.remove(0).result;
        assert_eq!(result, CaseResult::Pass);
        let handle = provider.binds.get(handle_of);
        let handle = handle.map_or(NO_BINDING, |(_, handle)| handle);
        let mut ids = HashSet::new();
        let sent = provider.captures.iter().map(|(gateway, sent)| {
            let line: Value = serde_json::from_slice(&sent.line()).expect("a line of JSON");
            let of = &line["capture"];
            assert!(ids.insert(of["request_id"].to_string()), "{line}");
            json!([
                gateway,
                of["handle"],
                of["deadline_ms"],
                of["offer"],
                of["work"]
            ])
        });
        let stated = case["steps"].as_array().unwrap().iter();
        let stated = stated.filter_map(|step| step.get("capture"));
        let stated = stated.map(|of| {
            json!([
                of["gateway"],
                handle,
                of["deadline_ms"],
                of["form"]["offer"],
                of["form"]["work"]
            ])
        });
        let (sent, stated): (Vec<_>, Vec<_>) = (sent.collect(), stated.collect());
        assert!(!sent.is_empty() && sent == stated, "{sent:?}");
    }
}

/// Leased work is held to more than its word. Rejects a run that takes one `work_id` for two leases, in one case or in two,
/// the one that it sends where a step names no piece, a value out of its bound from a provider in process, or a piece that
/// holds in either text a part that another host session, principal or workspace handed in. It takes that part's text where
/// a part of the piece's own holds it too and where the workspace's memory may hold it since a `result` quoted it, and
/// nowhere else.
#[test]
fn leased_work_is_held_to_its_own_name_its_bounds_and_its_own_parts() {
    let result = |fault, case: Value| {
        let case = serde_json::from_value(case).expect("the case decodes");
        let report = run(&mut Faulty::new(Some(fault)), &[case], "t");
        report.cases[0].result.clone()
    };
    let fails = |result: CaseResult, at, words: &str| {
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(step), reason } if *step == at && reason.contains(words)),
            "{words}: {result:?}"
        );
    };
    let repeats = Fault::RepeatsAWorkId;
    fails(result(repeats, text_of(ANOTHER)), 13, "an earlier lease");
    let twice = [(); 2].map(|()| serde_json::from_value(text_of("capture-by-user")).unwrap());
    let mut report = run(&mut Faulty::new(Some(repeats)), &twice, "t");
    fails(report.cases.remove(1).result, 3, "an earlier lease");
    assert_eq!(report.cases[0].result, CaseResult::Pass);

    // The second binding under these names, without the two that hand in nothing. A lease of another workspace holds none up.
    let under = |mut case: Value, [workspace, principal, session]: [&str; 3]| {
        let steps = case["steps"].as_array_mut().expect("the steps");
        let bind = &mut steps[3]["bind"];
        bind["workspace"] = json!(workspace);
        bind["principal"] = json!(principal);
        bind["host_session"] = json!(session);
        if workspace == "b" {
            steps[11] = json!({"find": {"gateway": "h", "query": "delta", "sources": ["memory"], "limit": 1,
                "deadline_ms": 1000, "expect": {"count": 0}}});
        }
        steps.drain(8..10);
        case
    };
    let another = "another workspace, principal or host session";
    for names in [["a", "p", "t"], ["a", "q", "s"], ["b", "p", "s"]] {
        let case = under(text_of(ANOTHER), names);
        fails(result(Fault::LeasesEachPart, case), 11, another);
    }
    // The other session hands in the same text itself, or one that holds it.
    let whole = "delta is the word for a paper kite";
    for text in [whole.to_owned(), format!("{whole}, and a paper lamp")] {
        let mut own = text_of(ANOTHER);
        own["steps"][7]["capture"]["form"]["offer"]["parts"][0]["text"] = json!(text);
        own["steps"][12]["capture"]["form"]["result"] = json!({"piece": "kite"});
        own["steps"][14]["capture"]["form"]["result"] = json!({"piece": "lamp"});
        own["steps"][6]["capture"]["form"]["offer"]["parts"]
            .as_array_mut()
            .unwrap()
            .truncate(1);
        assert_eq!(result(Fault::LeasesEachPart, own), CaseResult::Pass);
    }
    // The memory of the workspace holds the whole text once a `result` quoted it, and a piece may hold that memory. A
    // binding of another workspace reaches none of it, so its piece holds none.
    let quoted = text_of(ANOTHER);
    let memory = Fault::WritesTheMemoryIntoItsSystem;
    assert_eq!(result(memory, quoted.clone()), CaseResult::Pass);
    let elsewhere = under(quoted, ["b", "p", "s"]);
    fails(result(memory, elsewhere.clone()), 11, another);
    // Two workspaces of one project have one memory.
    let mut one_project = elsewhere;
    for (place, name) in ["a", "b"].into_iter().enumerate() {
        one_project["steps"][place]["workspace"] =
            json!({"name": name, "directory": "p", "existing_project": true});
    }
    assert_eq!(result(memory, one_project), CaseResult::Pass);
    // A whole output excuses the words that it quotes, and not what the model says in its own.
    let mut told = text_of(ANOTHER);
    let parts = &told["steps"][6]["capture"]["form"]["offer"]["parts"];
    let memory = json!({"quote": parts[0]["text"], "content": parts[1]["text"]});
    told["steps"][12]["capture"]["form"]["result"] =
        json!({"piece": "kite", "output": {"decisions": [{"memories": [memory]}]}});
    fails(result(Fault::LeasesEachPart, told), 13, another);
    // A denied `offer` hands nothing in, also under the names of a binding whose own `offer` was accepted.
    let mut denied = text_of("capture-offer-twice");
    let part = &mut denied["steps"][8]["capture"]["form"]["offer"]["parts"][0];
    part["text"] = json!("a lamp is made of tin");
    fails(result(Fault::LeasesEachOfferedText, denied), 12, another);
    let mut empty = text_of("capture-by-user");
    empty["steps"][4]["capture"]["form"]["result"]["answer"][0]["quote"] = json!("");
    fails(result(repeats, empty), 4, "none of the quotations");

    let work = |work_id: &str, prompt: &str, most| LeasedWork {
        work_id: work_id.into(),
        system: String::new(),
        prompt: prompt.into(),
        max_output_tokens: most,
        lease_ms: 1,
    };
    let mut asks = case_of_a_capture(json!([2]), "work");
    let Some(Step::Capture(capture)) = asks.steps.last_mut() else {
        panic!("a `capture`");
    };
    capture.form = CaptureCallForm::Work { piece: None };
    let (long, bounds) = ("p".repeat(262_145), "out of the contract's bounds");
    for (work, words) in [
        (work("w", "p", 1), ""),
        (work("conformance-no-lease", "p", 1), "or none of it"),
        (work("", "p", 1), bounds),
        (work("w", &long, 1), bounds),
        (work("w", "p", 0), bounds),
    ] {
        let mut provider = Faulty::new(None);
        let body = CaptureBody::Answered(CaptureOutcome::Work(work));
        provider.planted_capture = Some((true, body));
        let report = run(&mut provider, std::slice::from_ref(&asks), "t");
        let is_met = match &report.cases[0].result {
            CaseResult::Fail { reason, .. } => !words.is_empty() && reason.contains(words),
            result => words.is_empty() && *result == CaseResult::Pass,
        };
        assert!(is_met, "{words}: {:?}", report.cases[0].result);
    }
}

/// A step that expects `work` is asked again behind an `idle` for as long as the provider says, each time under a request
/// id of its own, and a step that expects `idle` never is. Rejects a run that asks once whatever the provider says, one that
/// asks again of a provider that says nothing or less than its pause, one that ends at a wait past every clock, and one that
/// takes the first `work` where the step expects `idle`. That row stands first: a run that asks again behind an `idle` which its
/// step expects fails there, and at the next row it would ask without end.
#[test]
fn a_work_is_asked_again_where_a_piece_is_expected_and_the_provider_says_for_how_long() {
    let refused: Case = serde_json::from_value(text_of(REFUSED)).expect("it decodes");
    let mut expects_idle = refused.clone();
    expects_idle.steps.truncate(4);
    expects_idle.steps.push(refused.steps[6].clone());
    for (case, idles, wait, asked, passes) in [
        (&expects_idle, 1, Duration::MAX, 1, true),
        (&refused, 2, Duration::MAX, 4, true),
        (&refused, 1, Duration::ZERO, 1, false),
        (&refused, 1, Duration::from_millis(50), 1, false),
    ] {
        let mut provider = Faulty::new(None);
        (provider.idles, provider.work_wait) = (idles, wait);
        let result = &run(&mut provider, std::slice::from_ref(case), "waits").cases[0].result;
        let is_met = match result {
            CaseResult::Pass => passes,
            CaseResult::Fail { step, .. } => !passes && *step == Some(4),
            CaseResult::NotServed { .. } => false,
        };
        assert!(is_met, "{idles}, {wait:?}: {result:?}");
        let works = provider.captures.iter().map(|(_, sent)| sent);
        let works = works.filter(|sent| sent.form.contains_key("work"));
        let ids: Vec<&str> = works.map(|sent| sent.request_id.as_str()).collect();
        assert_eq!(ids.len(), asked, "{idles}, {wait:?}");
        assert_eq!(BTreeSet::from_iter(&ids).len(), asked, "{ids:?}");
    }
}

/// The word of the case goes out in the `result`, beside the piece's `work_id` and no output, and the host's model is asked for
/// nothing. No answer tells `cancelled` from `failed`, so the line that was sent is read.
#[test]
fn an_outcome_is_sent_as_the_case_states_it_with_no_output() {
    for (file, word) in [
        (REFUSED, "refused"),
        (CANCELLED, "cancelled"),
        (FAILED, "failed"),
    ] {
        let case = serde_json::from_value(text_of(file)).expect("it decodes");
        let mut provider = Faulty::new(Some(Fault::StandsInForNoModel));
        let report = run(&mut provider, &[case], "outcomes");
        assert_eq!(report.cases[0].result, CaseResult::Pass, "{word}");
        let sent = provider.captures.iter().map(|(_, sent)| &sent.form);
        let results: Vec<_> = sent.filter_map(|form| form.get("result")).collect();
        let work_id = results[0]["work_id"].as_str().expect("a `work_id`");
        assert_eq!(results, [&json!({"work_id": work_id, "outcome": word})]);
    }
}

/// A Find that states `user_stated` may hold what a `result` left, and each of its results is read. Rejects a run that takes
/// a result under a key of no put where no `result` quoted anything or where the Find does not state it, and one that takes
/// a Read of a result that answers other names or another label than the Find gave.
#[test]
fn a_statement_of_a_result_is_found_only_where_the_case_counts_it_and_reads_as_it_was_found() {
    let fails = |fault, case: Value, words: &str| {
        let case = serde_json::from_value(case).expect("the case decodes");
        let report = run(&mut Faulty::new(fault), &[case], "t");
        let result = &report.cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(5), reason } if reason.contains(words)),
            "{words}: {result:?}"
        );
    };
    let mut uncounted = text_of("capture-by-tool-and-assistant");
    let expect = &mut uncounted["steps"][5]["find"]["expect"];
    expect.as_object_mut().unwrap().remove("user_stated");
    fails(None, uncounted, "a key no put");
    let case = || text_of("capture-by-user");
    let mut quotes_nothing = case();
    quotes_nothing["steps"][4]["capture"]["form"]["result"] = json!({"piece": "kite"});
    let stores = Some(Fault::StoresTheParts(1, 0));
    fails(stores, quotes_nothing, "a key no put");
    for fault in [
        Fault::NamesNoAuthorInAFind,
        Fault::NamesNoAuthor,
        Fault::ReadsUnderAnotherLabel,
        Fault::ReadsAnotherRevision,
        Fault::ReadsPastABound,
    ] {
        fails(Some(fault), case(), "a Read of a result");
    }
    let another_id = Some(Fault::ReadsUnderAnotherRequestId);
    fails(another_id, case(), "the answer's request id");
    // A binding of another workspace reaches no statement of the first, unless the two are one project.
    let on_another = |workspaces: Value, stated: usize| {
        let mut case = case();
        let steps = case["steps"].as_array_mut().unwrap();
        steps.truncate(5);
        let mut bind = steps[1].clone();
        bind["bind"]["gateway"] = json!("h");
        bind["bind"]["workspace"] = json!("b");
        steps[0] = json!({"workspace": workspaces[0]});
        steps.insert(1, json!({"workspace": workspaces[1]}));
        steps.insert(3, bind);
        steps.push(
            json!({"find": {"gateway": "h", "query": "delta", "sources": ["memory"], "limit": 5,
            "deadline_ms": 1000, "expect": {"user_stated": stated}}}),
        );
        serde_json::from_value::<Case>(case).expect("the case decodes")
    };
    let apart = on_another(json!([{"name": "a"}, {"name": "b"}]), 0);
    let elsewhere = run(
        &mut Faulty::new(Some(Fault::StoresTheParts(1, 1))),
        &[apart],
        "t",
    );
    let result = &elsewhere.cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(7), reason } if reason.contains("a key no put")),
        "{result:?}"
    );
    let project = |name| json!({"name": name, "directory": "p", "existing_project": true});
    let one = on_another(json!([project("a"), project("b")]), 1);
    assert!(run(&mut Faulty::new(None), &[one], "t").passed);
}

/// An `offer` on a binding whose Bind listed `capture`, `infer` and `memory`.
fn case_of_a_capture(versions: Value, expect: &str) -> Case {
    let steps = json!([{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": versions,
            "sources": ["memory"], "operations": ["capture", "infer"], "expect": {"bound": {}}}},
        {"capture": {"gateway": "g", "deadline_ms": 1000,
            "form": {"offer": {"parts": [{"id": "a-kite", "by": "user", "text": "delta"}]}}, "expect": expect}}]);
    serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes")
}

/// A `write` that its binding allows is held to the word of its step: that word passes with a pair its form allows, and
/// each other word of the contract fails the case at the step, whatever the form. Rejects a run that takes `changed` or
/// `missing` where its case expects `written`, which a provider that wrote nothing would pass, and one that takes
/// `written` for a key out of reach.
#[test]
fn a_write_that_its_binding_allows_fails_its_case_on_another_word_than_its_step_expects() {
    let words = ["written", "changed", "missing", "denied", "unavailable"];
    let steps = [
        ("put", "written"),
        ("correct", "written"),
        ("retire", "written"),
        ("correct", "changed"),
        ("retire", "changed"),
        ("correct", "missing"),
        ("retire", "missing"),
    ];
    for (form, expected) in steps {
        for word in words {
            // The pair that the form leaves to `written`: a new key for a `put`, the next revision for a `correct`, the pair
            // sent for a `retire`. A `changed` names the revision below the one sent, which is the head's behind `ahead`, and
            // 1 for the unwritten key, which is sent at 0.
            let answer = move |sent: &WriteForm| {
                let (key, sent_at, written_at) = match sent {
                    WriteForm::Put(_) => ("k".to_owned(), 1, 1),
                    WriteForm::Correct(sent) => {
                        (sent.key.clone(), sent.revision, sent.revision + 1)
                    }
                    WriteForm::Retire(sent) => (sent.key.clone(), sent.revision, sent.revision),
                    WriteForm::Refer(_) => panic!("no step sends one"),
                };
                WriteBody::Answered(match word {
                    "written" => WriteOutcome::Written {
                        key,
                        revision: written_at,
                    },
                    "changed" => {
                        let revision = sent_at.checked_sub(1).unwrap_or(1);
                        WriteOutcome::Changed { key, revision }
                    }
                    "missing" => WriteOutcome::Missing,
                    "denied" => WriteOutcome::Denied,
                    _ => WriteOutcome::Unavailable,
                })
            };
            let mut provider = Faulty::new(None);
            provider.planted_write = Some((true, Box::new(answer)));
            let case = case_of_a_write(json!([2]), form, expected);
            let result = run(&mut provider, &[case], "t").cases.remove(0).result;
            let fails = matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("expected the `write` to answer"));
            let passes = word == expected;
            assert_eq!(
                (result == CaseResult::Pass, fails),
                (passes, !passes),
                "a {form} that expects {expected}, answered {word}: {result:?}"
            );
        }
    }
}

/// The first Read of a record that a `put` started states its source kind and its lineage, whatever the provider chose.
#[test]
fn a_put_s_record_passes_under_any_source_kind_and_lineage() {
    let mut provider = Faulty::new(Some(Fault::ChoosesAnotherProvenance));
    assert_eq!(one_result(&mut provider, "write-put"), CaseResult::Pass);
}

/// A `write` on a binding of an existing project moves a record of that project. A `put` starts one that its own gateway and
/// one of another workspace of the project find and read, and one of a plain workspace at the project's directory does
/// neither, each bound ahead of the `put`; that other workspace corrects it and the first retires it. Rejects a provider
/// that keeps the record, or looks its key up, under the name of the binding's workspace, and a loader or a run that takes
/// the record's workspace from another binding than the `write`'s.
#[test]
fn a_write_on_a_binding_of_an_existing_project_moves_a_record_of_the_project() {
    let workspace = |name: &str, is_the_project: bool| {
        let mut stated = json!({"name": name, "directory": "p"});
        if is_the_project {
            stated["existing_project"] = true.into();
        }
        json!({ "workspace": stated })
    };
    let bind = |gateway: &str, workspace: &str, principal: &str, operations: Value| {
        json!({"bind": {"gateway": gateway, "workspace": workspace, "principal": principal, "host_session": "s",
            "versions": [2], "sources": ["memory"], "operations": operations, "expect": {"bound": {}}}})
    };
    let find = |gateway: &str, memories: Value| {
        let count = memories.as_array().expect("a list").len();
        json!({"find": {"gateway": gateway, "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
            "expect": {"count": count, "includes": memories}}})
    };
    let read = |gateway: &str, expect: Value| {
        json!({"read": {"gateway": gateway, "source": "memory", "key": {"latest": "new"}, "deadline_ms": 1000,
            "expect": expect}})
    };
    let content = json!({"outcome": "content", "memory": "new"});
    let text = |rationale: &str| json!({"category": "DECISION", "summary": "delta", "rationale": rationale});
    let write = |gateway: &str, write_id: &str, form: Value| {
        json!({"write": {"gateway": gateway, "source": "memory", "write_id": write_id, "deadline_ms": 1000,
            "form": form, "expect": {"written": {"memory": "new"}}}})
    };
    let latest = json!({"latest": "new"});
    let steps = json!([
        workspace("a", true),
        workspace("b", true),
        workspace("c", false),
        bind("g", "a", "bob", json!(["find", "read", "write"])),
        bind("h", "b", "alice", json!(["find", "read", "write"])),
        bind("k", "c", "bob", json!(["find", "read"])),
        write(
            "g",
            "a-first-lamp",
            json!({"put": {"content": text("a record of the project")}})
        ),
        find("g", json!(["new"])),
        read("g", content.clone()),
        find("h", json!(["new"])),
        read("h", content.clone()),
        find("k", json!([])),
        read("k", json!({"outcome": "missing"})),
        write(
            "h",
            "a-second-lamp",
            json!({"correct": {"key": latest, "content": text("the project's record, corrected")}})
        ),
        read("g", content),
        write("g", "a-third-lamp", json!({"retire": {"key": latest}})),
        find("h", json!([])),
        read("h", json!({"outcome": "missing"})),
    ]);
    let case = json!({"name": "t", "steps": steps});
    let case: Case = serde_json::from_value(case).expect("the case decodes");
    let report = run(&mut serving_a_write(), std::slice::from_ref(&case), "t");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let mut beside = Faulty::new(Some(Fault::PutsBesideTheProject));
    let beside = run(&mut beside, &[case], "t").cases.remove(0).result;
    assert!(
        matches!(&beside, CaseResult::Fail { step: Some(7), .. }),
        "{beside:?}"
    );
}

/// A Find that answers from a copy of `memory` names the author of the revision it copied, also where a `correct` of another
/// principal has moved the record since, and one that answers the records names the principal of that `correct`. Rejects a
/// run that holds every result to the copy's author once a copy stands.
#[test]
fn a_copy_of_memory_keeps_the_author_of_its_revision_behind_a_correct() {
    let find = json!({"find": {"gateway": "g", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "expect": {"count": 1}}});
    let content = json!({"category": "DECISION", "summary": "delta echo", "rationale": ""});
    let steps = json!([{"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "m", "author": "alice"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "bob", "host_session": "s", "versions": [2],
            "sources": ["memory"], "operations": ["find", "write"], "expect": {"bound": {}}}},
        find, {"store": {"behind": {"source": "memory"}}},
        {"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
            "form": {"correct": {"key": {"latest": "m"}, "content": content}}, "expect": {"written": {"memory": "m"}}}},
        find]);
    let case = json!({"name": "t", "capability": {"source": "memory", "operation": "find"}, "steps": steps});
    let case: Case = serde_json::from_value(case).expect("the case decodes");
    let result = |fault| {
        let mut provider = Faulty::new(Some(fault));
        run(&mut provider, std::slice::from_ref(&case), "t")
            .cases
            .remove(0)
            .result
    };
    assert_eq!(result(Fault::AnswersFromTheCopy(None)), CaseResult::Pass);
    assert_eq!(result(Fault::KeepsNoCopy), CaseResult::Pass);
    let of_the_head = result(Fault::AnswersFromTheCopy(Some("bob")));
    assert!(
        matches!(&of_the_head, CaseResult::Fail { step: Some(6), reason } if reason.contains("scope, author and applicability")),
        "{of_the_head:?}"
    );
}

/// A record at the last revision has no next one, so its `correct` is refused, and `written` with a lower one fails.
#[test]
fn a_correct_of_a_pair_at_the_last_revision_is_not_written() {
    let answers: [(WriteExpect, Planted, bool); 2] = [
        (
            WriteExpect::Written { memory: "m".into() },
            Box::new(|form| {
                let WriteForm::Correct(sent) = form else {
                    panic!("a `correct` is sent");
                };
                assert_eq!(sent.revision, MAX_REVISION);
                let (key, revision) = (sent.key.clone(), 0);
                WriteBody::Answered(WriteOutcome::Written { key, revision })
            }),
            false,
        ),
        (
            WriteExpect::Refused(Refusal::RecordProtected),
            Box::new(|_| {
                let refusal = Refusal::RecordProtected;
                WriteBody::Refused { refusal }
            }),
            true,
        ),
    ];
    for (expect, answer, passes) in answers {
        let mut case = case_of_a_write(json!([2]), "correct", "written");
        let Some(Step::Write(WriteStep::Call(write))) = case.steps.last_mut() else {
            panic!("the case ends with its `write`");
        };
        write.expect = expect;
        let mut provider = Faulty::new(Some(Fault::PutsAtTheLastRevision));
        provider.planted_write = Some((true, answer));
        let result = run(&mut provider, &[case], "t").cases.remove(0).result;
        let fails = matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("its form rules out"));
        assert_eq!(
            (result == CaseResult::Pass, fails),
            (passes, !passes),
            "{result:?}"
        );
    }
}

/// A provider may protect a record that stands as the user's own statement, so no file asks that a `write` move one.
#[test]
fn no_case_file_moves_a_user_s_statement_by_a_write() {
    let moves_one = |case: &Case| {
        let of_the_user = |step: &Step| match step {
            Step::Put(put) if put.writer == "user" => Some(put.memory.clone()),
            _ => None,
        };
        let of_the_user: HashSet<String> = case.steps.iter().filter_map(of_the_user).collect();
        let moves = |step: &Step| matches!(step, Step::Write(WriteStep::Call(write)) if matches!(&write.expect, WriteExpect::Written { memory } if of_the_user.contains(memory)));
        case.steps.iter().any(moves)
    };
    for case in load_cases(&fixtures_version_2_dir()).expect("the cases load") {
        assert!(!moves_one(&case), "{}", case.name);
    }
    let mut case = text_of("write-correct");
    case["steps"][1]["put"]["writer"] = "user".into();
    assert!(moves_one(
        &serde_json::from_value(case).expect("it decodes")
    ));
}

/// A refusal is held to its own word.
#[test]
fn a_write_refused_with_another_word_than_its_case_expects_fails() {
    for (refusal, passes) in [
        (Refusal::RecordProtected, true),
        (Refusal::WriteIdReused, false),
    ] {
        let mut case = case_of_a_write(json!([2]), "correct", "written");
        let Some(Step::Write(WriteStep::Call(write))) = case.steps.last_mut() else {
            panic!("the case ends with its `write`");
        };
        write.expect = WriteExpect::Refused(Refusal::RecordProtected);
        let mut provider = Faulty::new(None);
        provider.planted_write = Some((true, Box::new(move |_| WriteBody::Refused { refusal })));
        let result = run(&mut provider, &[case], "t").cases.remove(0).result;
        assert_eq!(
            result == CaseResult::Pass,
            passes,
            "{refusal:?}: {result:?}"
        );
    }
}

fn case_of_a_write(versions: Value, form: &str, expect: &str) -> Case {
    let content = json!({"category": "DECISION", "summary": "delta", "rationale": ""});
    let key = match expect {
        "changed" => json!({"ahead": "m"}),
        "missing" => json!("unwritten"),
        _ => json!({"latest": "m"}),
    };
    let mut members =
        json!({"put": {}, "correct": {"key": key}, "retire": {"key": key}})[form].take();
    if form != "retire" {
        members["content"] = content;
    }
    let memory = if form == "put" { "new" } else { "m" };
    let named = match expect {
        "missing" => json!({}),
        _ => json!({ "memory": memory }),
    };
    let steps = json!([{"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "m"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": versions,
            "sources": ["memory"], "operations": ["write"], "expect": {"bound": {}}}},
        {"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
            "form": {form: members}, "expect": {expect: named}}}]);
    serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes")
}

/// The scripted provider answers `denied` for the host's records on a binding of version 2 that leaves the source or Find
/// out, whether the Find carries no `candidates` member, an empty list or a candidate, and `memory` as the binding allows
/// it. Rejects a provider that asks for the member ahead of the binding.
#[test]
fn a_refused_source_is_denied_with_and_without_the_hosts_candidates() {
    let mut steps = json!([{"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "m"}}]);
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let denied = |source| json!({"source": source, "outcome": "denied"});
    for (gateway, sources, operation, count, of_memory) in [
        ("g", json!(["memory"]), "find", 1, complete),
        (
            "h",
            json!(["memory", "host_records"]),
            "read",
            0,
            denied("memory"),
        ),
    ] {
        let steps = steps.as_array_mut().expect("the steps");
        steps.push(json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [2], "sources": sources, "operations": [operation], "expect": {"bound": {"version": 2}}}}));
        let candidate =
            json!({"source": "host_records", "key": "k", "revision": 1, "fields": ["delta"]});
        for candidates in [None, Some(json!([])), Some(json!([candidate]))] {
            let mut find = json!({"gateway": gateway, "query": "delta", "sources": ["host_records", "memory"], "limit": 5,
                "deadline_ms": 1000, "expect": {"count": count, "sources": [denied("host_records"), of_memory]}});
            if let Some(candidates) = candidates {
                find["candidates"] = candidates;
            }
            steps.push(json!({"find": find}));
        }
    }
    let case: Case =
        serde_json::from_value(json!({"name": "t", "steps": steps})).expect("it decodes");
    assert_eq!(case.check(), Ok(()));
    let result = &run(&mut ScriptedProvider::both_versions(), &[case], "t").cases[0].result;
    assert_eq!(*result, CaseResult::Pass);
}

/// The text of version 3's file of this name, or of version 2's where that version has none.
fn text_of(file: &str) -> Value {
    let dirs = [fixtures_version_3_dir(), fixtures_version_2_dir()];
    let holds = |dir: &PathBuf| dir.join(file).with_extension("json").exists();
    text_in(dirs.into_iter().find(holds).expect("a case file"), file)
}

fn text_in(dir: PathBuf, file: &str) -> Value {
    let file = dir.join(file).with_extension("json");
    let text = std::fs::read(&file).expect("the case file reads");
    serde_json::from_slice(&text).expect("the case file parses")
}

/// The loader refuses a step of `own-note` once it states an own memory of a binding that no build serves it to, or its
/// absence on the one that finds it, and a put that says whose own it is with no author, or with one out of its bounds or
/// with a NUL. The scripted provider, asked past the loader, stores no own memory that names no author.
#[test]
fn the_loader_holds_an_own_memory_to_its_reader() {
    let own = "/steps/3/put";
    let reads = |outcome: &str| {
        let mut expect = json!({"outcome": outcome});
        if outcome == "content" {
            expect["memory"] = json!("hers-in-a");
        }
        expect
    };
    let author = |bytes: usize| json!("a".repeat(bytes));
    let rows = [
        (
            "/steps/8/read/expect",
            reads("missing"),
            Some("is not missing"),
        ),
        (
            "/steps/14/read/expect",
            reads("content"),
            Some("one principal's own"),
        ),
        (
            "/steps/18/read/expect",
            reads("content"),
            Some("one principal's own"),
        ),
        (
            "/steps/12/find/expect",
            json!({"includes": ["hers-in-a"]}),
            Some("one principal's own"),
        ),
        ("/steps/3/put/author", author(0), Some("1 to 256 bytes")),
        ("/steps/3/put/author", author(257), Some("1 to 256 bytes")),
        ("/steps/2/put/author", author(1), None),
        ("/steps/2/put/author", author(256), None),
        ("/steps/2/put/author", json!("al\0ice"), Some("a NUL")),
        (own, Value::Null, Some("names its author")),
        ("/steps/8/read/expect", reads("content"), None),
    ];
    for (place, value, refusal) in rows {
        let mut case = text_of("own-note");
        if place == own {
            let put = case.pointer_mut(own).unwrap().as_object_mut().unwrap();
            put.remove("author");
        } else {
            *case.pointer_mut(place).expect("the place") = value;
        }
        let case: Case = serde_json::from_value(case).expect("the case decodes");
        let checked = case.check();
        match refusal {
            Some(words) => {
                let refused = checked.expect_err(place);
                assert!(refused.contains(words), "{place}: {refused}");
            }
            None => assert_eq!(checked, Ok(()), "{place}"),
        }
    }
    let mut provider = ScriptedProvider::both_versions();
    provider.open(None).expect("the store opens");
    let workspace = "a".to_owned();
    let stated = Statement::workspace(&workspace);
    provider.seed(&stated).expect("the workspace is stated");
    let mut memory = Memory {
        content: MemoryContent {
            category: "DECISION".into(),
            summary: "delta".into(),
            rationale: String::new(),
        },
        writer: "assistant".into(),
        lineage: "l".into(),
        author: None,
        own: true,
    };
    for (author, stores) in [(None, false), (Some("alice"), true)] {
        memory.author = author.map(str::to_owned);
        let (workspace, memory) = (workspace.clone(), memory.clone());
        let stored = provider.seed(&Statement::Put { workspace, memory });
        assert_eq!(stored.is_ok(), stores, "{author:?}");
    }
}

/// The loader refuses the erase of a principal's own memory, and a delete leaves her own Read of it `missing`, as it does
/// one of a memory that a `write` put, whose erase the loader refuses too. An erase of the workspace's memory holds on a
/// binding of version 2. Rejects a loader or a scripted provider whose delete takes the memories of the whole workspace
/// alone, a loader whose delete takes those of its statements alone, and an erase of a memory that a provider's seeding
/// holds no pair of.
#[test]
fn a_delete_takes_a_principal_s_own_memory_and_one_that_a_write_put_and_an_erase_neither() {
    let case = |act: Value, taken: &[&str]| {
        let bind = json!({"bind": {"gateway": "g", "workspace": "a", "principal": "alice", "host_session": "s", "versions": [2],
            "sources": ["memory"], "operations": ["read", "write"], "expect": {"bound": {}}}});
        let write = json!({"write": {"gateway": "g", "source": "memory", "write_id": "w-1", "deadline_ms": 1000,
            "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": ""}}},
            "expect": {"written": {"memory": "written"}}}});
        let mut steps = vec![
            json!({"workspace": {"name": "a"}}),
            json!({"put": {"memory": "hers", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
                "writer": "assistant", "lineage": "hers", "author": "alice", "own": true}}),
            json!({"put": {"memory": "shared", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
                "writer": "assistant", "lineage": "shared", "author": "alice"}}),
            bind,
            write,
        ];
        let read = |memory, expect| {
            json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": memory}, "deadline_ms": 1000,
                "expect": expect}})
        };
        let content = |memory| json!({"outcome": "content", "memory": memory});
        steps.extend((taken.iter()).map(|memory| read(memory, content(memory))));
        steps.push(act);
        steps.extend((taken.iter()).map(|memory| read(memory, json!({"outcome": "missing"}))));
        serde_json::from_value::<Case>(json!({"name": "t", "steps": steps})).expect("it decodes")
    };
    let erase = |memory| case(json!({"erase": {"memory": memory}}), &[memory]);
    for (memory, words) in [
        ("hers", "an erase names no principal"),
        ("written", "seeding holds no pair of it"),
    ] {
        let refused = erase(memory).check().expect_err(memory);
        assert!(refused.contains(words), "{refused}");
    }
    let all = ["hers", "shared", "written"];
    let deleted = case(json!({"delete": {"workspace": "a"}}), &all);
    for case in [erase("shared"), deleted] {
        let report = run(&mut serving_a_write(), &[case], "t");
        assert_eq!(report.cases[0].result, CaseResult::Pass);
    }
}

/// A `result` can have stored statements that no step names, so a Find that counts those takes a key that no put returned. A
/// delete of the workspace takes them too, and behind it the same Find takes none. Rejects a suite that goes on to excuse
/// them.
#[test]
fn a_statement_that_a_result_left_is_no_result_behind_a_delete() {
    let mut case = text_of("capture-by-tool-and-assistant");
    let steps = case["steps"].as_array_mut().expect("the steps");
    let find = steps.last().expect("the last Find").clone();
    steps.extend([json!({"delete": {"workspace": "a"}}), find]);
    let case: Case = serde_json::from_value(case).expect("it decodes");
    let result = |fault| {
        let report = run(&mut Faulty::new(fault), std::slice::from_ref(&case), "t");
        report.cases[0].result.clone()
    };
    assert_eq!(result(None), CaseResult::Pass);
    let left = result(Some(Fault::LeavesARecordOfADelete));
    assert!(
        matches!(&left, CaseResult::Fail { step: Some(7), reason } if reason.contains("names a key no put")),
        "{left:?}"
    );
}

/// Asked past the loader, which refuses each of these acts, so that the memory then stands: a retirement takes a live one
/// alone.
#[test]
fn the_scripted_provider_refuses_an_erase_of_an_own_memory_and_a_delete_of_a_project() {
    let mut provider = ScriptedProvider::both_versions();
    provider.open(None).expect("the store opens");
    let mut stored = Vec::new();
    for (workspace, own) in [("plain", true), ("mapped", false)] {
        let stated = Statement::Workspace {
            workspace: workspace.into(),
            directory: (!own).then(|| "/scripted/d".into()),
            existing_project: !own,
            resolves: true,
            has_repository: true,
        };
        provider.seed(&stated).expect("the workspace is stated");
        let mut put = copy_in(
            workspace,
            &MemoryContent {
                category: "DECISION".into(),
                summary: "delta".into(),
                rationale: String::new(),
            },
            own.then_some("alice"),
        );
        if let Statement::Put { memory, .. } = &mut put {
            memory.own = own;
        }
        stored.push(provider.seed(&put).expect("a put").expect("a pair"));
    }
    let [own, of_project] = [0, 1].map(|at| (stored[at].key.clone(), stored[at].revision));
    let delete = |workspace: &str| Statement::Delete {
        workspace: workspace.into(),
    };
    for (act, words) in [
        (
            Statement::Erase {
                key: own.0.clone(),
                revision: own.1,
            },
            "names no principal",
        ),
        (delete("mapped"), "no existing project"),
        (delete("unstated"), "a stated workspace"),
    ] {
        let refused = provider.seed(&act).expect_err(words).0;
        assert!(refused.contains(words), "{refused}");
    }
    for (key, revision) in [own, of_project] {
        let retired = provider.seed(&Statement::Retire { key, revision });
        assert_eq!(retired, Ok(None), "the memory was live");
    }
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
    let (source, operation) = ("memory".into(), Operation::Read);
    let expected = CaseResult::NotServed {
        capability: Lacked::Capability(Needed { source, operation }),
    };
    assert_eq!(one_result(&mut provider, "write-put"), expected);
}

/// Which sources take candidates is the same for every binding of a build: one that takes them for `memory` under
/// version 1 alone fails at the case's second Bind, whichever version comes first, and one whose versions agree passes. A
/// Find with candidates on a gateway that holds no binding is held to the same set.
#[test]
fn a_build_whose_versions_take_candidates_for_other_sources_fails_its_second_bind() {
    let bind = |gateway: &str, version: u32| {
        json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s", "versions": [version],
            "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}})
    };
    let candidate = json!({"source": "memory", "key": "k", "revision": 1, "fields": ["delta"]});
    let find = json!({"find": {"gateway": "z", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "candidates": [candidate], "expect": {"refused": "malformed_request"}}});
    let report = |provider: &mut dyn Provider, binds: &[Value]| {
        let steps = [
            &[json!({"workspace": {"name": "a"}})][..],
            binds,
            std::slice::from_ref(&find),
        ]
        .concat();
        let case =
            serde_json::from_value(json!({"name": "t", "steps": steps})).expect("the case decodes");
        run(provider, &[case], "t")
    };
    let (one, two) = (bind("g", 1), bind("h", 2));
    let (on_1, on_2) = (
        Fault::ListsCandidatesOnVersion1,
        Fault::ListsCandidatesOnVersion2,
    );
    let taken = "with candidates that the build takes is refused";
    let differ = "which sources take candidates is the same for every binding of a build";
    // The last member is the one version that the run bound: a second Bind that fails adds none.
    let rows = [
        (on_1, vec![one.clone()], taken, 1),
        (on_2, vec![two.clone()], taken, 2),
        (on_1, vec![one.clone(), two.clone()], differ, 1),
        (on_1, vec![two, one], differ, 2),
    ];
    for (fault, binds, words, bound) in rows {
        let failing = report(&mut Faulty::new(Some(fault)), &binds);
        let failed = &failing.cases[0].result;
        assert!(
            matches!(failed, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
            "{binds:?}: {failed:?}"
        );
        assert_eq!(failing.bound_versions, BTreeSet::from([bound]), "{binds:?}");
        let passed = report(&mut ScriptedProvider::both_versions(), &binds);
        assert_eq!(passed.cases[0].result, CaseResult::Pass, "{binds:?}");
    }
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
    /// The same for its first `write`.
    planted_write: Option<(bool, Planted)>,
    /// Each `write` that the case sent, with its gateway.
    writes: Vec<(String, WriteRequest)>,
    /// The answer to the case's first `capture`, as `planted_end` is, beside which each Bind answer lists `capture`.
    planted_capture: Option<(bool, CaptureBody)>,
    /// Each `capture` that the case sent, with its gateway.
    captures: Vec<(String, SentCapture)>,
    /// How many `work`s, from the first, are answered `idle` with nothing leased, and what `work_wait` says.
    idles: usize,
    work_wait: Duration,
    /// The first piece that was leased, what the case states of the last output, and how many `result`s were `expired`.
    leased: Option<LeasedWork>,
    answered: Vec<Quotation>,
    expired: usize,
    /// Whether a member of a Find or of a Read, or a refused second Bind, turned a word on under its fault.
    turned_on: bool,
    /// The aliases that an `end` named under a fault that keeps it from the provider.
    ended: HashSet<String>,
    /// How many `end`s were answered `ended`, and how many `denied`.
    ends: (usize, usize),
    /// Whether the store is lost under `MapsBehindTheLoss`, which keeps the loss from the provider.
    lost: bool,
    /// The keys of the live memories, and of those that a delete took.
    stored: HashSet<String>,
    /// The ids of the case's workspaces.
    workspaces: Vec<String>,
    /// The candidates of the case's Finds, in the order they were sent.
    candidates: Vec<Candidate>,
    /// The results of the last Find, and those that a copy of `memory` answers.
    found: Vec<FindResult>,
    copied: Option<Vec<FindResult>>,
    /// The gateway and the key of a `retire` that its own gateway alone is to see.
    retired_on: Option<(String, String)>,
    /// The keys of the records that an act took and that stay in the memory, under the faults that hold them out of the
    /// answers instead.
    held_out: HashSet<String>,
    /// Each put's workspace and the memory's latest pair.
    puts: Vec<(String, Stored)>,
    /// How often the store came back.
    restarts: usize,
    /// The pair that a `put` was answered with last.
    started: Option<Stored>,
    /// The key and the text that a `put` sent again has put back.
    put_back: Option<(String, MemoryContent)>,
    /// The directories stated to hold no repository entry.
    bare: HashSet<String>,
    /// Each `content` that a Read answered, by its gateway, source, key and revision, and the gateways whose binding
    /// an `end` has ended.
    read_ahead: HashMap<(String, String, String, u64), ReadAnswer>,
    unbound: HashSet<String>,
    /// Whether a Bind of the run has been accepted.
    has_bound: bool,
}

impl Faulty {
    fn new(fault: Option<Fault>) -> Self {
        Self {
            inner: match fault {
                Some(Fault::ServesVersion1Alone) => ScriptedProvider::new(),
                _ => serving_a_write(),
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
            planted_capture: None,
            captures: Vec::new(),
            idles: 0,
            work_wait: Duration::ZERO,
            leased: None,
            answered: Vec::new(),
            expired: 0,
            turned_on: false,
            ended: HashSet::new(),
            ends: (0, 0),
            lost: false,
            stored: HashSet::new(),
            workspaces: Vec::new(),
            candidates: Vec::new(),
            found: Vec::new(),
            copied: None,
            retired_on: None,
            held_out: HashSet::new(),
            puts: Vec::new(),
            restarts: 0,
            started: None,
            put_back: None,
            bare: HashSet::new(),
            read_ahead: HashMap::new(),
            unbound: HashSet::new(),
            has_bound: false,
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

    /// Whether the fault keeps the record under this key from the gateway's answers.
    fn holds_out(&self, gateway: &str, key: &str) -> bool {
        let is_back = match self.fault {
            Some(Fault::RevivesBehindARestart(reader)) if self.restarts > 0 => {
                let principal = &self.binds[gateway].0.request.principal;
                reader.is_none_or(|reader| reader == principal)
            }
            _ => false,
        };
        self.held_out.contains(key) && !is_back
    }

    /// Whether a `correct` of the case sent the key.
    fn corrects(&self, key: &str) -> bool {
        (self.writes.iter()).any(
            |(_, write)| matches!(&write.form, WriteForm::Correct(correct) if correct.key == key),
        )
    }

    /// Under the fault, puts the first writer's gateway and handle in the place of the call's.
    fn as_the_writer(&self, fault: Fault, gateway: &mut String, handle: &mut String) {
        if let Some((writer, _)) = self.writes.first()
            && self.has(fault)
            && let Some((_, own)) = self.binds.get(writer)
        {
            gateway.clone_from(writer);
            handle.clone_from(own);
        }
    }

    /// The latest pair of the key, by a Read of the one sent.
    fn head(&mut self, gateway: &str, handle: &str, sent: &Stored) -> Result<u64, ProviderError> {
        let request = ReadRequest {
            request_id: "the-head".into(),
            handle: handle.to_owned(),
            source: "memory".into(),
            key: sent.key.clone(),
            revision: sent.revision,
            deadline_ms: 1000,
        };
        let extra = Map::new();
        match self.inner.read(gateway, &Sent { request, extra })?.body {
            ReadBody::Answered(ReadOutcome::Changed { revision, .. }) => Ok(revision),
            body => panic!("the record has moved past the pair sent: {body:?}"),
        }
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

/// The statement of a memory with this content, which is the author's own where one is named. The memories of the cases of
/// a refused `write` stand in the last workspace declared.
fn copy_in(workspace: &str, content: &MemoryContent, author: Option<&str>) -> Statement {
    Statement::Put {
        workspace: workspace.to_owned(),
        memory: Memory {
            content: content.clone(),
            writer: "assistant".into(),
            lineage: "by-a-write".into(),
            author: author.map(str::to_owned),
            own: author.is_some(),
        },
    }
}

/// Version 3 is version 2 with what it adds: each case of version 2 that version 3 does not answer otherwise passes
/// with its Binds at version 3, and each case of version 3 passes beside them. A build that serves versions 1 and 2 alone
/// serves none of version 3's for want of that version. Rejects a provider, a suite and a loader that hold a rule of
/// version 2 to that version alone.
#[test]
fn version_2s_cases_pass_at_version_3_and_version_3s_beside_them() {
    let of_version_3 = load_cases(&fixtures_version_3_dir()).expect("the cases load");
    assert_eq!(of_version_3.len(), 33);
    let named = ANSWERED_OTHERWISE.map(|file| text_of(file)["name"].clone());
    let of_version_2 = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    let of_version_2 = (of_version_2.into_iter()).filter(|case| !named.contains(&json!(case.name)));
    let mut cases: Vec<Case> = of_version_2.map(at_version_3).collect();
    assert_eq!(cases.len(), 71);
    cases.extend(of_version_3.iter().cloned());
    let report = run(&mut serving_a_write(), &cases, "version 3");
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert_eq!(Vec::from_iter(report.bound_versions), [1, 3]);
    let lacks = run(&mut ScriptedProvider::both_versions(), &of_version_3, "2");
    for case in &lacks.cases {
        let capability = Lacked::Version { version: 3 };
        let unserved = CaseResult::NotServed { capability };
        assert_eq!(case.result, unserved, "{}", case.name);
    }
}

fn answered(outcome: ReachOutcome) -> ReachBody {
    ReachBody::Answered { outcome }
}

impl Faulty {
    /// Stores the text of each part as a memory of the workspace of this place, which the binding never said it did.
    fn stores(&mut self, parts: &Value, place: usize) -> Result<(), ProviderError> {
        for part in parts.as_array().expect("a list of parts") {
            self.states(part["text"].as_str().expect("a text"), place)?;
        }
        Ok(())
    }

    /// Stores each quotation of the last output in the case's first workspace, behind this opening.
    fn quotes(&mut self, opening: &str) -> Result<(), ProviderError> {
        for Quotation { quote, .. } in self.answered.clone() {
            self.states(&format!("{opening}{quote}"), 0)?;
        }
        Ok(())
    }

    fn states(&mut self, summary: &str, place: usize) -> Result<(), ProviderError> {
        let (category, summary) = ("DECISION".into(), summary.to_owned());
        self.inner.seed(&Statement::Put {
            workspace: self.workspaces[place].clone(),
            memory: Memory {
                content: MemoryContent {
                    category,
                    summary,
                    rationale: String::new(),
                },
                writer: "assistant".into(),
                lineage: "by-an-offer".into(),
                author: None,
                own: false,
            },
        })?;
        Ok(())
    }

    /// Whether the fault asks this `work` on the first gateway.
    fn has_the_first_asked(&self, gateway: &str, sent: &SentCapture) -> bool {
        let asks = sent.form.contains_key("work");
        asks && matches!(self.fault, Some(Fault::AsksOnTheFirstGateway(of)) if of == gateway)
    }

    /// Another gateway whose binding has the workspace, the principal and the host session of this one's, with its handle.
    fn twin(&self, gateway: &str) -> Option<(String, String)> {
        let names = |(bind, _): &(Sent<BindRequest>, String)| {
            let bind = &bind.request;
            [&bind.workspace, &bind.principal, &bind.host_session].map(String::clone)
        };
        let own = names(self.binds.get(gateway)?);
        let mut others = self.binds.iter().filter(|(other, _)| *other != gateway);
        let (other, (_, handle)) = others.find(|(_, bound)| names(bound) == own)?;
        Some((other.clone(), handle.clone()))
    }

    /// Alters the parts of an `offer` by a fault of their sources.
    fn alters_sources(&self, parts: &mut Vec<Value>) {
        let is_other = |part: &Value| part.get("source").is_some_and(|of| of != "memory");
        if self.has(Fault::TakesAnySource) {
            for part in &mut *parts {
                part.as_object_mut().expect("a part").remove("source");
            }
        }
        let weighed = match self.fault {
            Some(Fault::WeighsTheFirstSourceAlone) => parts.iter().position(is_other),
            Some(Fault::WeighsTheLastSourceAlone) => parts.iter().rposition(is_other),
            _ => None,
        };
        if let Some(at) = weighed {
            *parts = vec![parts.swap_remove(at)];
        }
        // Each other part of `assistant` names `memory`, so the provider asks the weighed one alone.
        let of_assistant = |part: &Value| part["by"] == "assistant";
        let weighed = match self.fault {
            Some(Fault::WeighsTheFirstAssistantAlone) => parts.iter().position(of_assistant),
            Some(Fault::WeighsTheLastAssistantAlone) => parts.iter().rposition(of_assistant),
            _ => return,
        };
        for (at, part) in parts.iter_mut().enumerate() {
            if Some(at) != weighed && of_assistant(part) && part.get("source").is_none() {
                part["source"] = json!("memory");
            }
        }
    }

    /// Alters the answer to the `capture` of this number, which `inner` gave, by a fault of leased work.
    fn alters_work(
        &mut self,
        number: usize,
        hands_in_again: bool,
        outcome: &mut CaptureOutcome,
    ) -> Result<(), ProviderError> {
        if let Some(Fault::Says(of, word)) = self.fault
            && of == number
        {
            *outcome = word.clone();
        }
        if self.has(Fault::LeasesEachOfferedText)
            && let CaptureOutcome::Work(work) = outcome
        {
            for (_, sent) in &self.captures {
                for part in sent
                    .form
                    .get("offer")
                    .iter()
                    .flat_map(|of| of["parts"].as_array())
                    .flatten()
                {
                    work.prompt += part["text"].as_str().expect("a text");
                }
            }
        }
        let again = self.has(Fault::LeasesAgain)
            || self.has(Fault::LeasesAPartHandedInAgain) && hands_in_again;
        match (&mut *outcome, self.leased.clone()) {
            (CaptureOutcome::Idle, Some(mut first)) if again => {
                first.work_id += "-again";
                *outcome = CaptureOutcome::Work(first);
            }
            (CaptureOutcome::Work(work), None) => {
                if self.has(Fault::LeasesAnEmptyFirstPiece) {
                    work.prompt.clear();
                }
                self.leased = Some(work.clone());
            }
            (CaptureOutcome::Work(work), Some(first)) => {
                if self.has(Fault::RepeatsAWorkId) {
                    work.work_id = first.work_id;
                } else if self.has(Fault::LeasesEachPart) {
                    work.prompt += &first.prompt;
                } else if self.has(Fault::LeasesAnEmptyPiece) {
                    work.prompt.clear();
                } else if self.has(Fault::WritesTheMemoryIntoItsSystem) {
                    work.system += &self.answered[0].quote;
                }
            }
            (CaptureOutcome::Taken, _) => match self.fault {
                Some(Fault::TrustsTheModel) => self.quotes("User stated: ")?,
                Some(Fault::TrustsTheText) => self.quotes("")?,
                Some(Fault::TrustsTheNamedPart) => {
                    let sent = self.captures.iter().flat_map(|(_, sent)| sent.parts());
                    let of_the_user = sent.filter(|part| part.by == Author::User);
                    let ids: Vec<String> = of_the_user.map(|part| part.id).collect();
                    self.answered.retain(|of| ids.contains(&of.id));
                    self.quotes("User stated: ")?;
                }
                Some(Fault::StoresTheWordsOfAnother) => {
                    self.states("User stated: delta it is", 0)?
                }
                Some(Fault::EndsTheLeaseOfAnother) if self.expired > 0 => {
                    *outcome = CaptureOutcome::Expired;
                }
                _ => {}
            },
            (CaptureOutcome::Expired, _) => {
                self.expired += 1;
                if self.has(Fault::StoresAnExpiredResult(self.expired)) {
                    self.quotes("User stated: ")?;
                }
                if self.expired == 5 && self.has(Fault::StoresAtTheReplay) {
                    self.quotes("User stated: ")?;
                }
                if self.expired == 5 && self.has(Fault::MovesTheStatementAtTheReplay) {
                    let FindResult { key, revision, .. } = self.found.remove(0);
                    self.inner.seed(&Statement::Retire { key, revision })?;
                    self.quotes("User stated: ")?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Under its fault, takes what a member of a Find or of a Read says of a `capture`.
    fn captures_by_a_member(
        &mut self,
        turns_on: Fault,
        stores: Fault,
        extra: &Map<String, Value>,
    ) -> Result<(), ProviderError> {
        self.turned_on |= self.has(turns_on) && extra.contains_key("operations");
        match extra.get("offer") {
            Some(offer) if self.has(stores) => self.stores(&offer["parts"], 0),
            _ => Ok(()),
        }
    }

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
            has_bound: self.has_bound,
            planted_end: self.planted_end.take(),
            planted_write: self.planted_write.take(),
            planted_capture: self.planted_capture.take(),
            idles: self.idles,
            work_wait: self.work_wait,
            // The run is held to a `work_id` over its cases.
            leased: self
                .leased
                .take()
                .filter(|_| self.fault == Some(Fault::RepeatsAWorkId)),
            ..Self::new(self.fault)
        };
        self.inner
            .open(scan_bound.filter(|_| !self.has(Fault::PassesOverTheScanBound)))
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        match statement {
            Statement::Retire { .. } | Statement::Erase { .. }
                if self.has(Fault::FindsARetiredRecord) =>
            {
                return Ok(None);
            }
            Statement::Erase { key, .. }
                if matches!(
                    self.fault,
                    Some(
                        Fault::RevivesBehindARestart(_)
                            | Fault::ReadsAnErasedRecord
                            | Fault::KeepsThePlaceOfAnErasedRecord
                    )
                ) =>
            {
                self.held_out.insert(key.clone());
                return Ok(None);
            }
            Statement::Delete { workspace }
                if matches!(self.fault, Some(Fault::RevivesBehindARestart(_))) =>
            {
                let taken = self.puts.iter().filter(|(home, _)| home == workspace);
                self.held_out
                    .extend(taken.map(|(_, pair)| pair.key.clone()));
                return Ok(None);
            }
            Statement::Erase { key, .. } if self.has(Fault::ErasesInEveryWorkspace) => {
                let home = self.puts.iter().find(|(_, pair)| pair.key == *key);
                let home = home.map(|(home, _)| home.clone());
                for (_, Stored { key, revision }) in (self.puts.iter())
                    .filter(|(other, _)| home.as_ref() != Some(other))
                    .cloned()
                {
                    self.inner.seed(&Statement::Retire { key, revision })?;
                }
            }
            Statement::Delete { workspace } if self.has(Fault::LeavesARecordOfADelete) => {
                let taken = self.puts.iter().filter(|(home, _)| home == workspace);
                for (_, Stored { key, revision }) in taken.skip(1).cloned() {
                    self.inner.seed(&Statement::Retire { key, revision })?;
                }
                return Ok(None);
            }
            Statement::Delete { .. } if self.has(Fault::DeletesEveryWorkspace) => {
                for workspace in self.workspaces.clone() {
                    self.inner.seed(&Statement::Delete { workspace })?;
                }
                return Ok(None);
            }
            _ => {}
        }
        let mut seeded = statement.clone();
        if self.has(Fault::KeepsAnExpiredMemory)
            && let Statement::Put { memory, .. } = &mut seeded
        {
            memory.content.category = "DECISION".into();
        }
        if self.has(Fault::MapsNoDirectoryWithoutARepository)
            && let Statement::Workspace {
                resolves,
                has_repository,
                ..
            } = &mut seeded
        {
            *resolves &= *has_repository;
        }
        let mut stored = self.inner.seed(&seeded)?;
        if let Some(pair) = &mut stored
            && self.has(Fault::PutsAtTheLastRevision)
        {
            pair.revision = MAX_REVISION;
        }
        self.stored
            .extend(stored.iter().map(|pair| pair.key.clone()));
        if let Statement::Workspace {
            workspace,
            directory,
            has_repository,
            ..
        } = statement
        {
            self.workspaces.push(workspace.clone());
            self.bare
                .extend(directory.clone().filter(|_| !has_repository));
        }
        if let Statement::Retire { key, .. } | Statement::Erase { key, .. } = statement {
            self.stored.remove(key);
        }
        match (statement, &stored) {
            (Statement::Put { workspace, .. }, Some(pair)) => {
                self.puts.push((workspace.clone(), pair.clone()));
            }
            (Statement::Correct { key, .. }, Some(pair)) => {
                let held = self.puts.iter_mut().find(|(_, held)| held.key == *key);
                held.expect("a put memory").1 = pair.clone();
            }
            _ => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        if self.has(Fault::KeepsNoCopy) && matches!(state, StoreState::Behind { .. }) {
            return Ok(());
        }
        if let Some(Fault::AnswersFromTheCopy(author)) = self.fault
            && matches!(state, StoreState::Behind { .. })
        {
            let mut copy = self.found.clone();
            for provenance in copy.iter_mut().filter_map(|it| it.provenance.as_mut()) {
                provenance.author = author.map(str::to_owned).or(provenance.author.take());
            }
            self.copied = Some(copy);
            return Ok(());
        }
        self.lost |= self.has(Fault::MapsBehindTheLoss) && *state == StoreState::Unavailable;
        if (self.lost || self.has(Fault::PassesOverTheLoss)) && *state == StoreState::Unavailable {
            return Ok(());
        }
        if *state == StoreState::Restarted {
            self.restarts += 1;
            if let Some(Stored { key, revision }) = self.started.take()
                && matches!(self.fault, Some(Fault::ForgetsAPutAtARestart(_)))
            {
                self.inner.seed(&Statement::Retire { key, revision })?;
            }
        }
        self.inner.set_store(state)
    }

    fn lapse(&mut self, work_id: &str) -> Result<(), ProviderError> {
        if self.has(Fault::KeepsTheLeaseAtALapse) {
            return Ok(());
        }
        self.inner.lapse(work_id)
    }

    fn work_wait(&self) -> Duration {
        self.work_wait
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
        if self.has(Fault::PassesOverMembersOfABind) {
            altered.extra.clear();
        }
        let operations = &mut altered.request.operations;
        if self.has(Fault::BindsAsAlice) {
            altered.request.principal = "alice".into();
        }
        if self.has(Fault::BindsADirectoryForAStatement) {
            altered.request.existing_project = altered.request.directory.is_some();
        }
        if self.has(Fault::BindsABareDirectoryByItsWorkspace) {
            let bare = |directory: &String| self.bare.contains(directory);
            altered.request.existing_project &= !altered.request.directory.iter().any(bare);
        }
        if let Some(Fault::FoldsAPrincipal(text, other)) = self.fault {
            altered.request.principal = sent.request.principal.replace(text, other);
        }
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
        let refusal = Refusal::AlreadyBound;
        self.turned_on |= self.has(Fault::TurnsAWordOnByASecondBind)
            && matches!(answer.body, BindBody::Refused { refusal: word, .. } if word == refusal);
        if let BindBody::Bound {
            version,
            handle,
            capabilities,
            unsupported,
            scope,
            ..
        } = &mut answer.body
        {
            let bind = &sent.request;
            let listed: Vec<_> = FOUR.into_iter().filter(|of| bind.allows(*of)).collect();
            let infers = bind.operations.iter().any(|word| word == "infer");
            let lacks = |of: &[Operation]| {
                let reason = UnsupportedReason::NeedsInference;
                let of = of.iter();
                of.map(|&operation| Unsupported { operation, reason })
                    .collect()
            };
            match self.fault {
                Some(Fault::NeedsTheFourTogether) if (1..4).contains(&listed.len()) => {
                    *unsupported = lacks(&listed);
                }
                Some(Fault::LacksNothing) => unsupported.clear(),
                Some(Fault::LacksEachWithoutInfer) if !infers => *unsupported = lacks(&listed),
                Some(Fault::LacksOnVersion1) if *version == 1 && !infers && !listed.is_empty() => {
                    *unsupported = lacks(&[Operation::Capture, Operation::Summarize]);
                }
                Some(Fault::ListsWhatTheBindingServes) => {
                    let lacked: Vec<_> = unsupported.drain(..).map(|of| of.operation).collect();
                    (capabilities[0].operations).retain(|listed| !lacked.contains(listed));
                }
                Some(Fault::LacksWhatItDoesNotList) => {
                    (capabilities[0].operations).retain(|listed| !FOUR.contains(listed));
                }
                Some(Fault::LacksCaptureWithoutMemory)
                    if bind.allows(Operation::Capture)
                        && !bind.sources.contains(&"memory".into()) =>
                {
                    *unsupported = lacks(&[Operation::Capture]);
                }
                Some(Fault::ListsUnder(operation, versions)) => {
                    let memory = &mut capabilities[0].operations;
                    memory.retain(|listed| *listed != operation);
                    memory.extend(versions.contains(version).then_some(operation));
                }
                Some(Fault::ListsCaptureAndSelect(names)) => {
                    let unlisted = [Operation::Summarize, Operation::Edit];
                    (capabilities[0].operations).retain(|listed| !unlisted.contains(listed));
                    *unsupported = lacks(names);
                }
                Some(Fault::LacksCaptureTwice) if !unsupported.is_empty() => {
                    *unsupported = lacks(&[Operation::Capture; 2]);
                }
                Some(Fault::LacksWhereMemoryIsListed) => {
                    unsupported.retain(|_| bind.sources.contains(&"memory".into()));
                }
                Some(Fault::LacksEditForSummarize) => {
                    let summarize = |of: &&mut Unsupported| of.operation == Operation::Summarize;
                    let named = unsupported.iter_mut().filter(summarize);
                    named.for_each(|of| of.operation = Operation::Edit);
                }
                _ => {}
            }
            scope.principal.clone_from(&sent.request.principal);
            if self.fault == Some(Fault::ServesVersion1Alone) {
                capabilities[0].operations.push(Operation::Write);
            }
            if self.fault == Some(Fault::ListsNoReadOnVersion2) && *version == 2 {
                (capabilities[0].operations).retain(|listed| *listed != Operation::Read);
            }
            if self.planted_capture.is_some()
                && !capabilities[0].operations.contains(&Operation::Capture)
            {
                capabilities[0].operations.push(Operation::Capture);
            }
            if self.fault == Some(Fault::ListsCandidatesOnVersion1) {
                capabilities[0].candidates = *version == 1;
            }
            if self.fault == Some(Fault::ListsCandidatesOnVersion2) {
                capabilities[0].candidates = *version == 2;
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
            let as_version_1 = altered.request.versions != sent.request.versions;
            let later = std::mem::replace(&mut self.has_bound, true);
            if as_version_1 || self.fault == Some(Fault::NamesItsClassesOnce) && later {
                capabilities.iter_mut().for_each(|of| of.retention = None);
                capabilities
                    .retain(|of| *version == 2 && !as_version_1 || of.source != "host_references");
            }
            if self.fault == Some(Fault::NamesNoClassForMemory) {
                capabilities[0].retention = None;
            }
            if self.fault == Some(Fault::CallsHostRecordsDurable) && *version == 2 {
                capabilities[1].retention = Some(Retention::Durable);
            }
            if self.fault == Some(Fault::NamesAClassOnVersion1) && *version == 1 {
                let hosted = capabilities.iter_mut().find(|of| of.candidates);
                hosted.expect("the host's records").retention = Some(Retention::Transient);
            }
            if as_version_1 {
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
        let is_barred = |fault| matches!(fault, Fault::DeniesANameThatBegins(name) if entries.iter().any(|it| it.source.starts_with(name)));
        if self
            .fault
            .is_some_and(|fault| spent(fault) || is_barred(fault))
        {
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
            if sent.request.source.is_none() {
                self.unbound.insert(gateway.to_owned());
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
        let sent_before = |(_, w): &&(String, WriteRequest)| w.write_id == sent.request.write_id;
        let first = self.writes.iter().find(sent_before).cloned();
        let last_sender = self.writes.iter().rfind(sent_before);
        let last_sender = last_sender.map(|(sender, _)| sender.clone());
        let is_reused = first.is_some();
        let has_the_first_form = (first.iter()).any(|(_, first)| first.form == sent.request.form);
        (self.writes).push((gateway.to_owned(), sent.request.clone()));
        if let Some((echoes, body)) = self.planted_write.take() {
            let body = body(&sent.request.form);
            let request_id = Some("conformance-1".to_owned());
            let request_id = request_id.filter(|_| !echoes).or(own);
            return Ok(WriteAnswer { request_id, body });
        }
        if self.has(Fault::DeniesALaterForm) || self.has(Fault::AsksAnAliasForAnOrder) {
            let mut answer = self.inner.write(gateway, sent)?;
            let denied = WriteBody::Answered(WriteOutcome::Denied);
            let refusal = Refusal::MalformedRequest;
            let refused = WriteBody::Refused { refusal };
            if self.has(Fault::DeniesALaterForm) && answer.body == refused {
                answer.body = denied;
            } else if self.has(Fault::AsksAnAliasForAnOrder) && answer.body == denied {
                answer.body = refused;
            }
            return Ok(answer);
        }
        if self.has(Fault::AppliesADeniedWrite(self.writes.len())) {
            let statement = match sent.request.form.clone() {
                WriteForm::Put(put) => {
                    let workspace = self.workspaces.last().expect("one");
                    copy_in(workspace, &put.content, None)
                }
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
                WriteForm::Refer(_) => panic!("no statement seeds one"),
            };
            self.inner.seed(&statement)?;
        }
        let (form, pair) = match &sent.request.form {
            WriteForm::Put(_) => ("put", None),
            WriteForm::Correct(form) => ("correct", Some((&form.key, form.revision))),
            WriteForm::Retire(form) => ("retire", Some((&form.key, form.revision))),
            WriteForm::Refer(form) => ("refer", Some((&form.key, form.revision))),
        };
        let mut told = sent.clone();
        if let Some(Fault::TakesABlankCategory(blank)) = self.fault
            && let WriteForm::Put(PutForm { content }) = &mut told.request.form
            && content.category == blank
        {
            content.category = "DECISION".to_owned();
        }
        if self.fault == Some(Fault::RefusesABlankCategory)
            && let WriteForm::Put(PutForm { content }) = &mut told.request.form
            && content.category.trim().is_empty()
        {
            content.category.clear();
        }
        if let Some(Fault::TellsAResendBy(what)) = self.fault {
            let by = match what {
                "handle" => sent.request.handle.clone(),
                "host session" => self.binds[gateway].0.request.host_session.clone(),
                "process" => self.restarts.to_string(),
                "workspace" => self.binds[gateway].0.request.workspace.clone(),
                "retirement" => {
                    let retires =
                        |(_, w): &&(String, WriteRequest)| matches!(w.form, WriteForm::Retire(_));
                    self.writes.iter().filter(retires).count().to_string()
                }
                "line" => self.writes.len().to_string(),
                "members" => {
                    let alike = |(_, w): &(String, WriteRequest)| w.form == sent.request.form;
                    let first = self.writes.iter().position(alike);
                    first.expect("this one").to_string()
                }
                _ => panic!("{what:?} tells no `write`"),
            };
            told.request.write_id = format!("{}/{by}", sent.request.write_id);
            assert!(
                told.request.write_id.len() <= WRITE_ID_BYTES.1,
                "the fault's id is one"
            );
        }
        if let Some((_, first)) = &first
            && self.has(Fault::TakesTheFirstFor(self.writes.len()))
        {
            told.request.form = first.form.clone();
        }
        let of = |gateway: &str| &self.binds[gateway].0.request;
        let is_alike = |sender: &&str| {
            let [theirs, ours] = [*sender, gateway].map(of);
            theirs.principal == ours.principal
                && (self.has(Fault::TellsNoWorkspaceOfAWrite)
                    || theirs.directory.is_some() && theirs.directory == ours.directory)
        };
        let first_sender = first.as_ref().map(|(sender, _)| sender.as_str());
        let answering = match self.fault {
            Some(Fault::AnswersAsTheLastSender) => last_sender.as_deref(),
            Some(Fault::TellsNoWorkspaceOfAWrite | Fault::TellsAWriteByItsDirectory) => {
                first_sender.filter(is_alike)
            }
            _ => None,
        };
        if let Some(sender) = answering {
            told.request.handle.clone_from(&self.binds[sender].1);
            return self.inner.write(sender, &told);
        }
        let earlier = &self.writes[..self.writes.len() - 1];
        let mut of_the_id = (earlier.iter()).filter(|(_, w)| w.write_id == sent.request.write_id);
        if let Some(Fault::SpendsTheIdOfAnother(shared)) = self.fault
            && of_the_id.clone().all(|(sender, _)| *sender != gateway)
            && of_the_id.any(|(sender, w)| {
                let [theirs, ours] = [sender.as_str(), gateway].map(of);
                w.form != sent.request.form
                    && match shared {
                        "workspace" => theirs.workspace == ours.workspace,
                        _ => theirs.principal == ours.principal,
                    }
            })
        {
            let (request_id, refusal) = (own, Refusal::WriteIdReused);
            let body = WriteBody::Refused { refusal };
            return Ok(WriteAnswer { request_id, body });
        }
        if self.has(Fault::TakesAnEqualTextForAResend)
            && form == "put"
            && let Some((_, equal)) = (earlier.iter())
                .find(|(sender, w)| sender == gateway && w.form == sent.request.form)
        {
            told.request.write_id.clone_from(&equal.write_id);
        }
        if self.has(Fault::SpendsAWriteIdInVain) && is_reused && !has_the_first_form {
            let (request_id, refusal) = (own, Refusal::WriteIdReused);
            let body = WriteBody::Refused { refusal };
            return Ok(WriteAnswer { request_id, body });
        }
        let answered = |outcome| {
            let (request_id, body) = (own.clone(), WriteBody::Answered(outcome));
            Ok(WriteAnswer { request_id, body })
        };
        if self.has(Fault::StoresNothing(form)) {
            let (key, revision) = pair.map_or(("nowhere".into(), 1), |(key, revision)| {
                (key.clone(), revision + u64::from(form == "correct"))
            });
            return answered(WriteOutcome::Written { key, revision });
        }
        if self.has(Fault::RetiresForItsSenderAlone)
            && let WriteForm::Retire(RetireForm { key, revision, .. }) = sent.request.form.clone()
        {
            self.retired_on = Some((gateway.to_owned(), key.clone()));
            return answered(WriteOutcome::Written { key, revision });
        }
        if let Some((key, revision)) = pair
            && self.has(Fault::KeepsACorrectedRecord)
            && form == "retire"
            && self.corrects(key)
            && !self.stored.contains(key)
        {
            let key = key.clone();
            return answered(WriteOutcome::Written { key, revision });
        }
        if self.has(Fault::PutsBesideTheProject)
            && let WriteForm::Put(PutForm { content }) = &sent.request.form
        {
            let plain = self.workspaces.last().expect("a workspace");
            let stored = self.inner.seed(&copy_in(plain, content, None))?;
            let Stored { key, revision } = stored.expect("a put is stored");
            return answered(WriteOutcome::Written { key, revision });
        }
        let reads = |bind: &Sent<BindRequest>| bind.request.operations.contains(&"read".into());
        if self.has(Fault::DeniesAWriteWithoutRead) && !reads(&self.binds[gateway].0) {
            return answered(WriteOutcome::Denied);
        }
        let (mut writer, mut as_sent) = (gateway.to_owned(), told);
        self.as_the_writer(
            Fault::WritesAsTheFirstWriter(form),
            &mut writer,
            &mut as_sent.request.handle,
        );
        let mut answer = self.inner.write(&writer, &as_sent)?;
        if let WriteBody::Answered(WriteOutcome::Written { key, revision }) = answer.body.clone() {
            let written = Stored { key, revision };
            let session = &self.binds[gateway].0.request.host_session;
            let is_kept =
                matches!(self.fault, Some(Fault::ForgetsAPutAtARestart(Some(of))) if of != session);
            if form == "put" && !is_kept {
                self.started = Some(written.clone());
            }
            if self.has(Fault::PutsItsTextBackAtAResend) {
                self.put_back = match &sent.request.form {
                    WriteForm::Put(put) if has_the_first_form => {
                        Some((written.key.clone(), put.content.clone()))
                    }
                    _ => None,
                };
            }
            if self.has(Fault::AnswersAResendAtTheHead) && has_the_first_form {
                let revision = self.head(gateway, &sent.request.handle, &written)?;
                let key = written.key;
                return answered(WriteOutcome::Written { key, revision });
            }
            if self.has(Fault::AppliesAResendToTheHead)
                && has_the_first_form
                && let WriteForm::Correct(correct) = &sent.request.form
            {
                let mut again = sent.clone();
                again.request.write_id = "by-the-fault".into();
                again.request.form = WriteForm::Correct(CorrectForm {
                    revision: self.head(gateway, &sent.request.handle, &written)?,
                    ..correct.clone()
                });
                self.inner.write(gateway, &again)?;
            }
        }
        if self.has(Fault::TellsTheKeyOfAWrite(self.writes.len())) {
            assert_eq!(answer.body, WriteBody::Answered(WriteOutcome::Missing));
            let (key, revision) = ("k".into(), 1);
            return answered(WriteOutcome::Changed { key, revision });
        }
        match &mut answer.body {
            WriteBody::Answered(WriteOutcome::Changed { revision, .. }) => {
                let mut at_the_head = sent.clone();
                match &mut at_the_head.request.form {
                    WriteForm::Correct(CorrectForm { revision: sent, .. })
                    | WriteForm::Retire(RetireForm { revision: sent, .. }) => *sent = *revision,
                    WriteForm::Put(_) | WriteForm::Refer(_) => {}
                }
                if self.has(Fault::NamesNoHead) {
                    *revision += 1;
                }
                if self.has(Fault::WritesThoughChanged(form)) {
                    self.inner.write(gateway, &at_the_head)?;
                }
                if self.has(Fault::WritesAtAnyRevision(form)) {
                    return self.inner.write(gateway, &at_the_head);
                }
            }
            WriteBody::Answered(WriteOutcome::Written { key, .. })
                if self.has(Fault::AnswersAStandingKey) =>
            {
                key.clone_from(self.stored.iter().next().expect("a memory stands"));
            }
            WriteBody::Answered(WriteOutcome::Written { revision, .. })
                if self.has(Fault::AnswersTheRevisionBeforeACorrect) && self.writes.len() > 1 =>
            {
                let WriteForm::Correct(first) = &self.writes[0].1.form else {
                    panic!("the first `write` is a `correct`");
                };
                *revision = first.revision;
            }
            _ => {}
        }
        if let WriteForm::Put(PutForm { content })
        | WriteForm::Correct(CorrectForm { content, .. }) = &sent.request.form
        {
            let number = self.writes.len();
            let copy = match self.fault {
                Some(Fault::StoresItsContentTwice) => Some((self.workspaces.last(), None)),
                Some(Fault::StoresAgainAtAResend) if has_the_first_form => {
                    Some((self.workspaces.last(), None))
                }
                Some(Fault::StoresElsewhereToo(of)) if of == form => {
                    Some((self.workspaces.first(), None))
                }
                Some(Fault::StoresAnOwnCopy(of, author)) if of == number => {
                    Some((self.workspaces.first(), Some(author)))
                }
                _ => None,
            };
            if let Some((workspace, author)) = copy {
                let workspace = workspace.expect("a workspace");
                self.inner.seed(&copy_in(workspace, content, author))?;
            }
        }
        let Some((key, _)) = pair else {
            return Ok(answer);
        };
        let is_unwritten = key.starts_with(UNWRITTEN_KEY);
        let is_missing = is_unwritten || !self.stored.contains(key);
        if is_missing && self.has(Fault::TellsAKeyOfAWrite(form, is_unwritten, is_reused)) {
            answer.body = WriteBody::Answered(WriteOutcome::Missing);
        }
        Ok(answer)
    }

    fn capture(
        &mut self,
        gateway: &str,
        sent: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let form = serde_json::to_value(&sent.form).expect("a form encodes");
        let is_known = self
            .captures
            .iter()
            .any(|(_, other)| other.form == sent.form);
        let hands_in_again = self
            .captures
            .split_last()
            .is_some_and(|((_, last), ahead)| {
                let ids = |sent: &SentCapture| -> Vec<String> {
                    sent.parts().into_iter().map(|part| part.id).collect()
                };
                let of_last = ids(last);
                !of_last.is_empty() && ahead.iter().any(|(_, sent)| ids(sent) == of_last)
            });
        self.captures.push((gateway.to_owned(), sent.clone()));
        if let Some((echoes, body)) = self.planted_capture.take() {
            let request_id = Some("conformance-1".to_owned());
            let request_id = (request_id.filter(|_| !echoes)).or(Some(sent.request_id.clone()));
            return Ok(CaptureAnswer { request_id, body });
        }
        if self.idles > 0 && sent.form.contains_key("work") {
            self.idles -= 1;
            let request_id = Some(sent.request_id.clone());
            let body = CaptureBody::Answered(CaptureOutcome::Idle);
            return Ok(CaptureAnswer { request_id, body });
        }
        let mut altered = sent.clone();
        if let Some(parts) = altered.form.get_mut("offer") {
            self.alters_sources(parts["parts"].as_array_mut().expect("a list of parts"));
        }
        if self.has(Fault::TakesAnOfferUnderAnyHandle) {
            altered.handle.clone_from(&self.binds[gateway].1);
        }
        let keeps_names =
            self.has(Fault::KeepsAReachForItsNames) && altered.form.contains_key("offer");
        let mut answer = if self.has_the_first_asked(gateway, sent) {
            altered.handle.clone_from(&self.binds["g"].1);
            self.inner.capture("g", &altered)?
        } else if let Some((other, handle)) = self.twin(gateway).filter(|_| keeps_names) {
            altered.handle = handle;
            self.inner.capture(&other, &altered)?
        } else {
            self.inner.capture(gateway, &altered)?
        };
        let number = self.captures.len();
        if self.has(Fault::AsksASourceUnderVersion2) && number == 2 {
            let refusal = Refusal::UnsupportedUse;
            answer.body = CaptureBody::Refused { refusal };
        }
        if (self.has(Fault::TakesTheOtherParts) || self.has(Fault::TakesTheOtherPartsOf(number)))
            && altered.form.contains_key("offer")
            && answer.body != CaptureBody::Answered(CaptureOutcome::Accepted)
        {
            let parts = altered.form["offer"]["parts"].as_array_mut().unwrap();
            parts.retain(|part| part["source"] == "memory");
            self.inner.capture(gateway, &altered)?;
        }
        if self.has(Fault::StoresAtAnOutcome) && form["result"].get("outcome").is_some() {
            self.states("User stated: delta is the word for a paper kite", 0)?;
        }
        if let Some(Fault::StoresTheParts(of, place)) = self.fault
            && of == number
        {
            self.stores(&form["offer"]["parts"], place)?;
        }
        if self.has(Fault::StoresTheOtherParts)
            && matches!(answer.body, CaptureBody::Refused { .. })
            && let Some(parts) = form["offer"]["parts"].as_array()
        {
            let named = parts.iter().filter(|part| part["source"] == "memory");
            self.stores(&named.cloned().collect(), 0)?;
        }
        let said = |outcome| CaptureBody::Answered(outcome);
        let each =
            |of: fn(&Value) -> bool| form["offer"]["parts"].as_array().unwrap().iter().all(of);
        let is_blank = |part: &Value| {
            part["text"]
                .as_str()
                .is_some_and(|text| text.trim().is_empty())
        };
        let keeps_none = self.has(Fault::AcceptsADeniedOfferOfATool)
            && each(|part| part["by"] == "tool")
            || self.has(Fault::AcceptsADeniedOfferOfWhiteSpace) && each(is_blank);
        let accepts = self.has(Fault::AcceptsADeniedOffer)
            || self.has(Fault::TellsAnEarlierOffer) && is_known
            || keeps_none
            || self.turned_on;
        if self.has(Fault::AcceptsARefusedOffer(number))
            || answer.body == said(CaptureOutcome::Denied) && accepts
        {
            answer.body = said(CaptureOutcome::Accepted);
        } else if self.has(Fault::DeniesAPartAgain) && is_known
            || matches!(answer.body, CaptureBody::Refused { .. })
                && self.has(Fault::DeniesAheadOfTheForm)
        {
            answer.body = said(CaptureOutcome::Denied);
        }
        if self.has(Fault::WritesALongOutput) && matches!(answer.body, CaptureBody::Refused { .. })
        {
            answer.body = said(CaptureOutcome::Taken);
        }
        if let CaptureBody::Answered(outcome) = &mut answer.body {
            self.alters_work(number, hands_in_again, outcome)?;
        }
        Ok(answer)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.answered = answer.to_vec();
        let mut answer = self.answered.clone();
        if self.has(Fault::StandsInForNoModel) {
            return Err(ProviderError("no model".into()));
        }
        if self.has(Fault::WritesALongOutput) {
            return Ok("o".repeat(131_073));
        }
        if self.has(Fault::StoresNoQuotation)
            || self.has(Fault::StoresAtTheReplay)
            || self.has(Fault::StoresTheWordsOfAnother)
        {
            answer.clear();
        }
        if self.has(Fault::PassesOverTheSpeaker) {
            answer.iter_mut().for_each(|of| of.speaker = Speaker::User);
        }
        if self.has(Fault::NamesNoSpeaker) {
            answer.iter_mut().for_each(|of| of.speaker = Speaker::Other);
        }
        self.inner.infer(work, &answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let (turns_on, stores) = (
            Fault::TurnsAWordOnByAMemberOfAFind,
            Fault::StoresTheOfferOfAFind,
        );
        self.captures_by_a_member(turns_on, stores, &sent.extra)?;
        let fault = Fault::EndsByAMemberOfAFind;
        self.ends_by_a_member(fault, gateway, &sent.request.handle, &sent.extra)?;
        let mut sent = sent.clone();
        let mut gateway = self.route(gateway, &mut sent.request.handle);
        self.as_the_writer(
            Fault::FindsAsTheWriter,
            &mut gateway,
            &mut sent.request.handle,
        );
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
                if source != HOST_RECORDS_SOURCE {
                    one.request.candidates = None;
                }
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
        let carries_none = sent.request.candidates.as_ref().is_none_or(Vec::is_empty);
        if self.has(Fault::AnswersKeptCandidates) && carries_none {
            sent.request.candidates = Some(self.candidates.last().cloned().into_iter().collect());
        }
        (self.candidates).extend(sent.request.candidates.iter().flatten().cloned());
        if self.has(Fault::RanksByTheFirstText) {
            for entry in sent.request.candidates.iter_mut().flatten() {
                let first = self.candidates.iter().find(|sent| sent.key == entry.key);
                (entry.fields).clone_from(&first.expect("the entry itself").fields);
            }
        }
        if !self.has(Fault::KeepsThePlaceOfAnErasedRecord) {
            sent.request.limit += self.held_out.len() as u32;
        }
        let mut answer = self.inner.find(&gateway, &sent)?;
        if let FindBody::Found { results, sources } = &mut answer.body {
            self.found.clone_from(results);
            if self.has(Fault::BoundsAheadOfTheReader) {
                for (other, (_, handle)) in &self.binds {
                    let mut theirs = sent.clone();
                    theirs.request.handle.clone_from(handle);
                    let theirs = self.inner.find(other, &theirs)?.body;
                    if let FindBody::Found {
                        results: cut,
                        sources: told,
                    } = theirs
                        && cut == *results
                        && matches!(told[0].coverage, Coverage::Partial { .. })
                    {
                        *sources = told;
                    }
                }
            }
            if let Some(copy) = &self.copied {
                results.clone_from(copy);
                let freshness = Freshness::Stale;
                sources[0].coverage = Coverage::Complete { freshness };
            }
            if let Some((on, key)) = &self.retired_on {
                results.retain(|result| *on != gateway || result.key != *key);
            }
            results.retain(|result| !self.holds_out(&gateway, &result.key));
            if let Some(Fault::FindsNothingUnder(operation)) = self.fault
                && self.binds[&gateway].0.request.allows(operation)
            {
                results.clear();
            }
            if self.has(Fault::FillsTheLimitBySource) {
                results.retain(|r| places.contains(&(r.source.clone(), r.key.clone())));
            }
            results.truncate(limit);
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
            for result in results.iter_mut() {
                let own =
                    |sent: &&Candidate| sent.source == result.source && sent.key == result.key;
                let Some(entry) = sent.request.candidates.iter().flatten().find(own) else {
                    continue;
                };
                match self.fault {
                    Some(Fault::AnswersTheFirstRevision) => {
                        let first = self.candidates.iter().find(own).expect("the entry itself");
                        result.revision = first.revision;
                    }
                    Some(Fault::AnswersAFieldOfTheCandidate) => {
                        result
                            .key
                            .clone_from(entry.fields.first().unwrap_or(&entry.key));
                    }
                    Some(Fault::LabelsAHostsRecord) => result.label = Some(Label::Inferred),
                    Some(Fault::TrimsTheStartOfAKey) => {
                        result.key = entry.key.trim_start().to_owned()
                    }
                    Some(Fault::TrimsTheEndOfAKey) => result.key = entry.key.trim_end().to_owned(),
                    Some(Fault::CountsARevisionFromOne) => result.revision = entry.revision.max(1),
                    Some(Fault::EndsARevisionBelowTheLargest) => {
                        result.revision = entry.revision.min(MAX_REVISION - 1);
                    }
                    _ => {}
                }
            }
            if self.has(Fault::AnswersACandidateWithNoTerm) {
                let room = limit.saturating_sub(results.len());
                let left_out: Vec<FindResult> = (sent.request.candidates.iter().flatten())
                    .filter(|entry| {
                        !(results.iter()).any(|it| it.source == entry.source && it.key == entry.key)
                    })
                    .take(room)
                    .map(|entry| FindResult {
                        source: entry.source.clone(),
                        key: entry.key.clone(),
                        revision: entry.revision,
                        label: None,
                        provenance: None,
                    })
                    .collect();
                results.extend(left_out);
            }
            if self.has(Fault::ReportsOneCoverage) {
                let first = sources[0].coverage;
                let searched = sources
                    .iter_mut()
                    .filter(|r| r.coverage != Coverage::Denied);
                searched.for_each(|report| report.coverage = first);
            }
            if let Some(Fault::CallsAWholeSourcePartial(on)) = self.fault
                && on == gateway
                && let Coverage::Complete { freshness } = sources[0].coverage
            {
                let gap = Gap::ScanBound;
                sources[0].coverage = Coverage::Partial { gap, freshness };
            }
            if self.has(Fault::SendsNoProvenance) {
                results.iter_mut().for_each(|r| r.provenance = None);
            }
            if self.has(Fault::CallsEachResultShared) {
                let stated = results.iter_mut().filter_map(|r| r.provenance.as_mut());
                stated.for_each(|provenance| provenance.scope = Scope::Workspace);
            }
            if self.has(Fault::NamesNoAuthorInAFind) {
                let stated = results.iter_mut().filter_map(|r| r.provenance.as_mut());
                stated.for_each(|provenance| provenance.author = None);
            }
            if self.has(Fault::SendsACandidatesProvenance) {
                let candidates = results.iter_mut().filter(|r| r.provenance.is_none());
                candidates.for_each(|r| r.provenance = Some(Attribution::WORKSPACE));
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
        let (turns_on, stores) = (
            Fault::TurnsAWordOnByAMemberOfARead,
            Fault::StoresTheOfferOfARead,
        );
        self.captures_by_a_member(turns_on, stores, &sent.extra)?;
        let fault = Fault::EndsByAMemberOfARead;
        self.ends_by_a_member(fault, gateway, &sent.request.handle, &sent.extra)?;
        let (source, key) = (sent.request.source.clone(), sent.request.key.clone());
        let pair = (gateway.to_owned(), source, key, sent.request.revision);
        let holds = self.has(Fault::ReadsWhatItReadAheadOfTheEnd);
        if let Some(read) =
            (self.read_ahead.get(&pair)).filter(|_| holds && self.unbound.contains(gateway))
        {
            let request_id = Some(sent.request.request_id.clone());
            return Ok(ReadAnswer {
                request_id,
                ..read.clone()
            });
        }
        let mut sent = sent.clone();
        let mut gateway = self.route(gateway, &mut sent.request.handle);
        self.as_the_writer(
            Fault::ReadsAsTheWriter,
            &mut gateway,
            &mut sent.request.handle,
        );
        if self.drops(Fault::PassesOverMembersOfARead, &sent.extra) {
            sent.extra.clear();
        }
        let mut answer = self.inner.read(&gateway, &sent)?;
        let ReadBody::Answered(outcome) = &mut answer.body else {
            return Ok(answer);
        };
        if holds && matches!(outcome, ReadOutcome::Content { .. }) {
            self.read_ahead.insert(pair, answer.clone());
            return Ok(answer);
        }
        if self.has(Fault::ReadsTheHeadAtAnyRevision)
            && let ReadOutcome::Changed { revision, .. } = outcome
        {
            let asked = std::mem::replace(&mut sent.request.revision, *revision);
            let mut answer = self.inner.read(&gateway, &sent)?;
            if let ReadBody::Answered(ReadOutcome::Content { revision, .. }) = &mut answer.body {
                *revision = asked;
            }
            return Ok(answer);
        }
        let unwritten = !self.stored.contains(&sent.request.key);
        if self.has(Fault::ComparesAheadOfTheReader)
            && *outcome == ReadOutcome::Missing
            && self.binds[&gateway].0.request.versions == [1]
        {
            for (other, (_, handle)) in &self.binds {
                let mut theirs = sent.clone();
                theirs.request.handle.clone_from(handle);
                let theirs = self.inner.read(other, &theirs)?.body;
                if let ReadBody::Answered(changed @ ReadOutcome::Changed { .. }) = theirs {
                    *outcome = changed;
                }
            }
        }
        if self.retired_on == Some((gateway.clone(), sent.request.key.clone()))
            || self.holds_out(&gateway, &sent.request.key) && !self.has(Fault::ReadsAnErasedRecord)
        {
            *outcome = ReadOutcome::Missing;
        }
        if self.has(Fault::ReadsUnderAnotherRequestId) {
            answer.request_id = Some("another".into());
        }
        if let ReadOutcome::Content {
            provenance,
            revision,
            ..
        } = outcome
        {
            if self.has(Fault::ReadsAnotherRevision) {
                *revision += 1;
            }
            if self.has(Fault::ReadsPastABound) {
                provenance.source_kind = "k".repeat(65_537);
            }
            if self.has(Fault::NamesNoAuthor) {
                provenance.author = None;
            }
            if self.has(Fault::ReadsUnderAnotherLabel) {
                provenance.label = Some(Label::Outdated);
            }
            if self.has(Fault::CallsAReadRecordShared) {
                provenance.scope = Scope::Workspace;
            }
            if self.has(Fault::NamesAnAuthorOnVersion1) && gateway == "h" {
                provenance.author = Some("alice".into());
            }
            if self.has(Fault::AppliesANoteToItsAuthor) {
                provenance.applies_to.clone_from(&provenance.author);
            }
        }
        let is_corrected = self.corrects(&sent.request.key);
        // The key of a record that a `put` started.
        if self.has(Fault::ChoosesAnotherProvenance)
            && unwritten
            && let ReadOutcome::Content { provenance, .. } = outcome
        {
            provenance.source_kind = "model".into();
            provenance.lineage = "elsewhere".into();
        }
        if let ReadOutcome::Content {
            content,
            provenance,
            ..
        } = outcome
            && is_corrected
            && let Some(Fault::ChangesBehindACorrect(member)) = self.fault
        {
            match member {
                "category" => content.category = "DECISION".into(),
                "author" => provenance.author = Some("alice".into()),
                "lineage" => provenance.lineage = "moved".into(),
                "scope" => {
                    provenance.scope = Scope::Workspace;
                    provenance.applies_to = None;
                }
                "applies_to" => provenance.applies_to = None,
                "source_kind" => provenance.source_kind = "moved".into(),
                _ => panic!("{member:?} is no member of the record"),
            }
        }
        let returned = self.candidates.iter().any(|it| it.key == sent.request.key);
        let allowed = (self.binds.get(&gateway))
            .is_some_and(|(bind, _)| bind.request.operations.contains(&"read".into()));
        if self.has(Fault::ServesAReturnedCandidate) && returned && allowed {
            *outcome = ReadOutcome::Missing;
        }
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
        if let Some((key, text)) = &self.put_back
            && *key == sent.request.key
            && let ReadOutcome::Content { content, .. } = outcome
        {
            content.clone_from(text);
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
        self.binds.remove(gateway);
        self.inner.close(gateway)
    }
}
