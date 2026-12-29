//! A prototype of the outside seat h224, which the contract's document does not define: a stored reference to a record
//! that its host owns, on the scripted provider of [`ScriptedProvider::with_references`]. A `write` of the form `refer`
//! hands in the host's key, its revision and the metadata the host permits, and no content; a Find answers the reference
//! beside memories with that pair as stored; a Read of the pair answers `reference` and no content; and a scripted host
//! rereads each result through its own access and finds the record the same, changed, deleted or denied.
//!
//! Each expectation below is worked by hand from the rules that the test's comment names, and none is read back from
//! the provider.

use std::collections::BTreeMap;

use portable_conformance::{
    Memory, Provider, ReferenceReaders, ScriptedProvider, Sent, Statement, StoreState, Stored,
};
use portable_contract::{
    Attribution, BindBody, BindRequest, Capability, Coverage, EndBody, EndOutcome, EndRequest,
    FindAnswer, FindBody, FindRequest, Freshness, HOST_REFERENCES_SOURCE, Label, MemoryContent,
    Operation, ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody,
    ReadOutcome, ReadRequest, ReferForm, Refusal, Retention, RetireForm, Scope, SourceReport,
    WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::Map;

const MEMORY: &str = "memory";
const REFERENCES: &str = HOST_REFERENCES_SOURCE;

fn sent<T>(request: T) -> Sent<T> {
    let extra = Map::new();
    Sent { request, extra }
}

/// A gateway and the handle of its binding.
struct Bound {
    gateway: String,
    handle: String,
}

/// A provider that keeps references for the readers, with an open store that states each workspace.
fn opened(readers: ReferenceReaders, workspaces: &[&str]) -> ScriptedProvider {
    let mut provider = ScriptedProvider::with_references(readers);
    provider.open(None).expect("the store opens");
    for workspace in workspaces {
        let stated = Statement::Workspace {
            workspace: (*workspace).to_owned(),
            directory: None,
            existing_project: false,
            resolves: true,
        };
        provider.seed(&stated).expect("the workspace is stated");
    }
    provider
}

/// A memory of the workspace with the summary, which every principal of it reads.
fn put(provider: &mut ScriptedProvider, workspace: &str, summary: &str) -> Stored {
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: None,
        own: false,
    };
    let workspace = workspace.to_owned();
    let stored = provider.seed(&Statement::Put { workspace, memory });
    stored
        .expect("the memory is seeded")
        .expect("a put is stored")
}

/// Binds the gateway for the workspace and the principal, with `memory` and the references among its sources and
/// every operation allowed, and returns the binding and what the build lists.
fn bind(
    provider: &mut ScriptedProvider,
    gateway: &str,
    workspace: &str,
    principal: &str,
    versions: &[u32],
) -> (Bound, Vec<Capability>) {
    let request = BindRequest {
        request_id: format!("b-{gateway}"),
        versions: versions.to_vec(),
        workspace: workspace.to_owned(),
        principal: principal.to_owned(),
        host_session: format!("s-{gateway}"),
        sources: vec![MEMORY.to_owned(), REFERENCES.to_owned()],
        operations: ["find", "read", "write", "reach", "end"]
            .map(String::from)
            .to_vec(),
        directory: None,
        existing_project: false,
    };
    let answer = provider.bind(gateway, &sent(request)).expect("a Bind");
    let BindBody::Bound {
        handle,
        capabilities,
        ..
    } = answer.body
    else {
        panic!("the Bind is refused: {answer:?}");
    };
    let gateway = gateway.to_owned();
    (Bound { gateway, handle }, capabilities)
}

fn write(
    provider: &mut ScriptedProvider,
    bound: &Bound,
    write_id: &str,
    form: WriteForm,
) -> WriteBody {
    let request = WriteRequest {
        request_id: format!("w-{write_id}"),
        handle: bound.handle.clone(),
        source: REFERENCES.to_owned(),
        write_id: write_id.to_owned(),
        deadline_ms: 500,
        form,
    };
    let answer = provider.write(&bound.gateway, &sent(request));
    answer.expect("a write").body
}

/// Hands in a reference to the host's record `key` at `revision`, with the metadata the host permits.
fn refer(
    provider: &mut ScriptedProvider,
    bound: &Bound,
    write_id: &str,
    (key, revision): (&str, u64),
    fields: &[&str],
) -> WriteBody {
    let key = key.to_owned();
    let fields = fields.iter().map(|field| (*field).to_owned()).collect();
    let form = ReferForm {
        key,
        revision,
        fields,
    };
    write(provider, bound, write_id, WriteForm::Refer(form))
}

/// Takes the reference of the pair back.
fn retire(
    provider: &mut ScriptedProvider,
    bound: &Bound,
    write_id: &str,
    (key, revision): (&str, u64),
) -> WriteBody {
    let key = key.to_owned();
    write(
        provider,
        bound,
        write_id,
        WriteForm::Retire(RetireForm { key, revision }),
    )
}

fn written(key: &str, revision: u64) -> WriteBody {
    let key = key.to_owned();
    WriteBody::Answered(WriteOutcome::Written { key, revision })
}

fn find(
    provider: &mut ScriptedProvider,
    bound: &Bound,
    query: &str,
    sources: &[&str],
) -> FindAnswer {
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: bound.handle.clone(),
        query: query.to_owned(),
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        limit: 32,
        deadline_ms: 500,
        candidates: None,
    };
    provider
        .find(&bound.gateway, &sent(request))
        .expect("a Find")
}

/// The source, key and revision of each result in the answer's order, and each source's report.
fn found(answer: &FindAnswer) -> (Vec<(&str, &str, u64)>, &[SourceReport]) {
    let FindBody::Found { results, sources } = &answer.body else {
        panic!("the Find is refused: {answer:?}");
    };
    let pairs = results.iter();
    let pairs = pairs.map(|result| (result.source.as_str(), result.key.as_str(), result.revision));
    (pairs.collect(), sources)
}

fn read(provider: &mut ScriptedProvider, bound: &Bound, key: &str, revision: u64) -> ReadAnswer {
    let request = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: bound.handle.clone(),
        source: REFERENCES.to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 500,
    };
    provider
        .read(&bound.gateway, &sent(request))
        .expect("a Read")
}

fn outcome(answer: ReadAnswer) -> ReadOutcome {
    let ReadBody::Answered(outcome) = answer.body else {
        panic!("the Read is refused: {answer:?}");
    };
    outcome
}

fn report(source: &str, coverage: Coverage) -> SourceReport {
    let source = source.to_owned();
    SourceReport { source, coverage }
}

const COMPLETE: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

/// A record that the host owns: its current revision, its content, and the principals that may read it there.
struct Record {
    revision: u64,
    content: &'static str,
    readers: &'static [&'static str],
}

/// What the host's reread of a result finds, through its own access and for one principal.
#[derive(Debug, PartialEq, Eq)]
enum Reread {
    /// The record stands at the result's revision: the host uses its content.
    Same(&'static str),
    /// The record stands at another revision: the host uses the current content and hands the reference in again.
    Changed(u64, &'static str),
    /// The host holds no such record: it takes the reference back.
    Deleted,
    /// The principal may not read the record: the host shows nothing of the result.
    Denied,
}

/// A scripted host: the records it owns, by its own key. The provider sees none of this.
struct Host(BTreeMap<&'static str, Record>);

impl Host {
    fn reread(&self, principal: &str, key: &str, revision: u64) -> Reread {
        match self.0.get(key) {
            None => Reread::Deleted,
            Some(record) if !record.readers.contains(&principal) => Reread::Denied,
            Some(record) if record.revision == revision => Reread::Same(record.content),
            Some(record) => Reread::Changed(record.revision, record.content),
        }
    }
}

/// A binding of version 2 lists the references with their class, and one of version 1 is served nothing of them. The
/// hand-in answers the host's own pair; a Find answers that pair beside a memory, the memory first, since a memory
/// stands ahead of a candidate that holds as many terms; a Read of the pair answers `reference`, a Read of another
/// revision `changed` with the stored one, and a Read of another key `missing`. No answer holds the metadata, a member
/// `content`, or any member but the ones the lines below spell out.
///
/// A provider that answers a reference as a memory, with a key of its own or with `content`, fails here, and so does
/// one that returns the permitted metadata or lists the source for a binding of version 1.
#[test]
fn a_reference_is_found_beside_a_memory_under_the_hosts_pair_and_read_without_content() {
    let mut provider = opened(ReferenceReaders::Principal, &["ws-a"]);
    let memory = put(
        &mut provider,
        "ws-a",
        "the harbor lantern stands by the pier",
    );
    let (bound, capabilities) = bind(&mut provider, "g-1", "ws-a", "p-1", &[1, 2]);
    let listed = Capability {
        source: REFERENCES.to_owned(),
        operations: vec![Operation::Find, Operation::Read, Operation::Write],
        candidates: false,
        retention: Some(Retention::Reference),
    };
    assert_eq!(capabilities.last(), Some(&listed));

    let fields = ["harbor plan for the third quarter", "owner: finance"];
    let handed = refer(&mut provider, &bound, "w-1", ("doc/7", 41), &fields);
    assert_eq!(handed, written("doc/7", 41));

    let answer = find(&mut provider, &bound, "harbor", &[MEMORY, REFERENCES]);
    let (pairs, reports) = found(&answer);
    let expected = [
        (MEMORY, memory.key.as_str(), memory.revision),
        (REFERENCES, "doc/7", 41),
    ];
    assert_eq!(pairs, expected);
    assert_eq!(
        reports,
        [report(MEMORY, COMPLETE), report(REFERENCES, COMPLETE)]
    );
    let line = serde_json::to_string(&answer).expect("the answer encodes");
    let own = r#"{"source":"host_references","key":"doc/7","revision":41,"provenance":{"scope":"principal","author":"p-1","applies_to":"p-1"}}"#;
    assert!(line.contains(own), "{line}");
    assert!(
        !line.contains("plan") && !line.contains("finance"),
        "{line}"
    );

    let current = read(&mut provider, &bound, "doc/7", 41);
    let line = serde_json::to_string(&current).expect("the answer encodes");
    assert_eq!(
        line,
        r#"{"request_id":"r-1","outcome":"reference","revision":41}"#
    );
    let changed = ReadOutcome::Changed {
        key: "doc/7".to_owned(),
        revision: 41,
    };
    assert_eq!(outcome(read(&mut provider, &bound, "doc/7", 40)), changed);
    assert_eq!(
        outcome(read(&mut provider, &bound, "doc/8", 41)),
        ReadOutcome::Missing
    );

    // Version 1 names no class, so its binding is served no reference: the source is as one the build does not serve.
    let (first, capabilities) = bind(&mut provider, "g-2", "ws-a", "p-1", &[1]);
    assert!(
        capabilities
            .iter()
            .all(|listed| listed.source != REFERENCES)
    );
    let answer = find(&mut provider, &first, "harbor", &[REFERENCES]);
    let (pairs, reports) = found(&answer);
    assert_eq!(
        (pairs, reports),
        (vec![], &[report(REFERENCES, Coverage::Denied)][..])
    );
    assert_eq!(
        outcome(read(&mut provider, &first, "doc/7", 41)),
        ReadOutcome::Denied
    );
    let denied = WriteBody::Answered(WriteOutcome::Denied);
    assert_eq!(
        refer(&mut provider, &first, "w-2", ("doc/9", 1), &["harbor"]),
        denied
    );
}

/// The host's reread settles each result. Principal p-1 hands in four references whose metadata holds one word; the
/// host then changes one record and deletes another, and a third was never p-2's to read. A Find of p-2, in a
/// workspace whose references every principal finds, answers all four at the revisions handed in, in the keys' byte
/// order, with `complete` and `current`: the provider cannot tell that two are behind and one is denied. The reread
/// finds them changed, deleted, denied and the same. The host then hands the changed one in again and takes the
/// deleted one back, and the next Find answers the three that stand, the changed one at its new revision.
///
/// A provider that follows the host's record by itself, or that drops a reference it cannot check, fails here; so
/// does a host that trusts a result's revision without the reread, which would show the old text of `doc/changed`.
#[test]
fn the_hosts_reread_finds_a_result_the_same_changed_deleted_or_denied() {
    let everyone: &[&str] = &["p-1", "p-2"];
    let record = |revision, content, readers| Record {
        revision,
        content,
        readers,
    };
    let mut host = Host(BTreeMap::from([
        ("doc/changed", record(7, "the ledger of March", everyone)),
        ("doc/deleted", record(2, "the ledger of April", everyone)),
        ("doc/denied", record(3, "the ledger of the board", &["p-1"])),
        ("doc/same", record(5, "the ledger of May", everyone)),
    ]));
    let mut provider = opened(ReferenceReaders::Workspace, &["ws-a"]);
    let (first, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    for (at, (key, record)) in host.0.iter().enumerate() {
        let handed = refer(
            &mut provider,
            &first,
            &format!("w-{at}"),
            (key, record.revision),
            &["ledger"],
        );
        assert_eq!(handed, written(key, record.revision));
    }
    host.0.get_mut("doc/changed").expect("a record").revision = 8;
    host.0.get_mut("doc/changed").expect("a record").content = "the ledger of March, corrected";
    host.0.remove("doc/deleted");

    let (second, _) = bind(&mut provider, "g-2", "ws-a", "p-2", &[2]);
    let answer = find(&mut provider, &second, "ledger", &[REFERENCES]);
    let (pairs, reports) = found(&answer);
    let handed_in = [
        (REFERENCES, "doc/changed", 7),
        (REFERENCES, "doc/deleted", 2),
        (REFERENCES, "doc/denied", 3),
        (REFERENCES, "doc/same", 5),
    ];
    assert_eq!(pairs, handed_in);
    assert_eq!(reports, [report(REFERENCES, COMPLETE)]);
    let rereads: Vec<Reread> = (pairs.iter())
        .map(|(_, key, revision)| host.reread("p-2", key, *revision))
        .collect();
    let settled = [
        Reread::Changed(8, "the ledger of March, corrected"),
        Reread::Deleted,
        Reread::Denied,
        Reread::Same("the ledger of May"),
    ];
    assert_eq!(rereads, settled);

    // The host's acts behind the reread: the changed record is handed in again, and the deleted one is taken back.
    assert_eq!(
        refer(
            &mut provider,
            &second,
            "w-again",
            ("doc/changed", 8),
            &["ledger"]
        ),
        written("doc/changed", 8)
    );
    assert_eq!(
        retire(&mut provider, &second, "w-gone", ("doc/deleted", 2)),
        written("doc/deleted", 2)
    );
    let changed = ReadOutcome::Changed {
        key: "doc/changed".to_owned(),
        revision: 8,
    };
    assert_eq!(
        outcome(read(&mut provider, &second, "doc/changed", 7)),
        changed
    );
    assert_eq!(
        outcome(read(&mut provider, &second, "doc/deleted", 2)),
        ReadOutcome::Missing
    );
    let answer = find(&mut provider, &second, "ledger", &[REFERENCES]);
    let standing = [
        (REFERENCES, "doc/changed", 8),
        (REFERENCES, "doc/denied", 3),
        (REFERENCES, "doc/same", 5),
    ];
    assert_eq!(found(&answer).0, standing);
}

/// A reference is its principal's own: the principal that handed it in finds and reads it from any gateway of the
/// workspace, and a second principal of the workspace, the same principal in a second workspace, and a binding of
/// version 1 are answered as if it was never handed in. A second principal's `retire` of the pair answers `missing` and
/// takes nothing back. Where the provider keeps references for the workspace, the second principal finds the pair, and
/// the answer says who handed it in.
///
/// A provider that keeps one reference a key for a whole workspace, or for the whole store, fails the first half.
#[test]
fn a_reference_is_answered_to_the_principal_that_handed_it_in_and_to_no_other_binding() {
    let mut provider = opened(ReferenceReaders::Principal, &["ws-a", "ws-b"]);
    let (first, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    assert_eq!(
        refer(
            &mut provider,
            &first,
            "w-1",
            ("doc/7", 41),
            &["harbor plan"]
        ),
        written("doc/7", 41)
    );
    let nothing = (vec![], &[report(REFERENCES, COMPLETE)][..]);
    for (gateway, workspace, principal) in [("g-2", "ws-a", "p-2"), ("g-3", "ws-b", "p-1")] {
        let (other, _) = bind(&mut provider, gateway, workspace, principal, &[2]);
        let answer = find(&mut provider, &other, "harbor", &[REFERENCES]);
        assert_eq!(found(&answer), nothing, "{gateway}");
        assert_eq!(
            outcome(read(&mut provider, &other, "doc/7", 41)),
            ReadOutcome::Missing
        );
        let missing = WriteBody::Answered(WriteOutcome::Missing);
        assert_eq!(retire(&mut provider, &other, "w-2", ("doc/7", 41)), missing);
    }
    let (again, _) = bind(&mut provider, "g-4", "ws-a", "p-1", &[2]);
    let answer = find(&mut provider, &again, "harbor", &[REFERENCES]);
    assert_eq!(found(&answer).0, [(REFERENCES, "doc/7", 41)]);

    let mut provider = opened(ReferenceReaders::Workspace, &["ws-a"]);
    let (first, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    assert_eq!(
        refer(
            &mut provider,
            &first,
            "w-1",
            ("doc/7", 41),
            &["harbor plan"]
        ),
        written("doc/7", 41)
    );
    let (second, _) = bind(&mut provider, "g-2", "ws-a", "p-2", &[2]);
    let answer = find(&mut provider, &second, "harbor", &[REFERENCES]);
    assert_eq!(found(&answer).0, [(REFERENCES, "doc/7", 41)]);
    let FindBody::Found { results, .. } = &answer.body else {
        panic!("{answer:?}");
    };
    let shared = Attribution {
        scope: Scope::Workspace,
        author: Some("p-1".to_owned()),
        applies_to: None,
    };
    assert_eq!(results[0].provenance, Some(shared));
    assert_eq!(results[0].label, None::<Label>);
}

/// A reread behind the cut starves a reader. The host owns forty records whose permitted metadata holds one word, and
/// p-2 may read the last eight of them in the keys' byte order. Where references are the workspace's, p-1 hands in all
/// forty and p-2's Find at the highest limit, 32, answers the first 32 keys, since equal ranks take the keys' byte
/// order: the reread denies every one, so p-2 is shown nothing though eight records it may read match, the report says
/// `complete`, and the contract holds no second page. Where a reference is its principal's own and the host hands in
/// for each principal what that principal read, p-2's Find answers its eight and the reread keeps all of them.
///
/// A provider that trims by the reader behind its ranked cut, as the first half does, passes the earlier tests and
/// fails the second half's count of eight.
#[test]
fn a_reread_behind_the_cut_starves_a_reader_and_a_principals_own_references_do_not() {
    let keys: Vec<String> = (0..40).map(|at| format!("doc/{at:02}")).collect();
    let reads = |principal: &str, key: &str| principal == "p-1" || key >= "doc/32";
    let kept = |provider: &mut ScriptedProvider, bound: &Bound, principal: &str| -> Vec<String> {
        let answer = find(provider, bound, "ledger", &[REFERENCES]);
        let (pairs, reports) = found(&answer);
        assert_eq!(reports, [report(REFERENCES, COMPLETE)]);
        let kept = pairs.iter().filter(|(_, key, _)| reads(principal, key));
        kept.map(|(_, key, _)| (*key).to_owned()).collect()
    };

    let mut provider = opened(ReferenceReaders::Workspace, &["ws-a"]);
    let (first, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    for key in &keys {
        assert_eq!(
            refer(&mut provider, &first, key, (key, 1), &["ledger"]),
            written(key, 1)
        );
    }
    let (second, _) = bind(&mut provider, "g-2", "ws-a", "p-2", &[2]);
    let answer = find(&mut provider, &second, "ledger", &[REFERENCES]);
    let answered: Vec<&str> = found(&answer).0.iter().map(|(_, key, _)| *key).collect();
    assert_eq!(
        answered,
        keys[..32].iter().map(String::as_str).collect::<Vec<_>>()
    );
    assert_eq!(kept(&mut provider, &second, "p-2"), Vec::<String>::new());

    let mut provider = opened(ReferenceReaders::Principal, &["ws-a"]);
    for (gateway, principal) in [("g-1", "p-1"), ("g-2", "p-2")] {
        let (bound, _) = bind(&mut provider, gateway, "ws-a", principal, &[2]);
        for key in keys.iter().filter(|key| reads(principal, key)) {
            assert_eq!(
                refer(&mut provider, &bound, key, (key, 1), &["ledger"]),
                written(key, 1)
            );
        }
        let expected = if principal == "p-1" {
            &keys[..32]
        } else {
            &keys[32..]
        };
        assert_eq!(
            kept(&mut provider, &bound, principal),
            expected,
            "{principal}"
        );
    }
}

/// A `write` sent again takes no further effect and answers the first write's pair; under the same `write_id` another
/// write is refused; a `retire` of a revision that is not the stored one answers `changed` with the stored one and
/// takes nothing back. An `end` of the source denies it to its binding and leaves the reference in the store, where a
/// second gateway finds it, and so does a binding made behind a restart of the store. A `retire` of the pair takes it
/// out of every answer.
///
/// A provider that keeps references with the binding, or that drops them at an `end` or at a restart, fails here.
#[test]
fn a_reference_outlives_its_binding_and_a_restart_and_ends_at_its_retire() {
    let mut provider = opened(ReferenceReaders::Principal, &["ws-a"]);
    let (first, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    let fields = ["harbor plan"];
    assert_eq!(
        refer(&mut provider, &first, "w-1", ("doc/7", 41), &fields),
        written("doc/7", 41)
    );
    assert_eq!(
        refer(&mut provider, &first, "w-1", ("doc/7", 41), &fields),
        written("doc/7", 41)
    );
    let reused = WriteBody::Refused {
        refusal: Refusal::WriteIdReused,
    };
    assert_eq!(
        refer(&mut provider, &first, "w-1", ("doc/7", 42), &fields),
        reused
    );
    let stands = WriteOutcome::Changed {
        key: "doc/7".to_owned(),
        revision: 41,
    };
    assert_eq!(
        retire(&mut provider, &first, "w-2", ("doc/7", 40)),
        WriteBody::Answered(stands)
    );

    let end = EndRequest {
        request_id: "e-1".to_owned(),
        handle: first.handle.clone(),
        source: Some(REFERENCES.to_owned()),
    };
    let ended = provider
        .end(&first.gateway, &sent(end))
        .expect("an end")
        .body;
    assert_eq!(
        ended,
        EndBody::Answered {
            outcome: EndOutcome::Ended
        }
    );
    let answer = find(&mut provider, &first, "harbor", &[REFERENCES]);
    assert_eq!(
        found(&answer),
        (vec![], &[report(REFERENCES, Coverage::Denied)][..])
    );
    assert_eq!(
        outcome(read(&mut provider, &first, "doc/7", 41)),
        ReadOutcome::Denied
    );
    let denied = WriteBody::Answered(WriteOutcome::Denied);
    assert_eq!(retire(&mut provider, &first, "w-3", ("doc/7", 41)), denied);

    let (second, _) = bind(&mut provider, "g-2", "ws-a", "p-1", &[2]);
    let answer = find(&mut provider, &second, "harbor", &[REFERENCES]);
    assert_eq!(found(&answer).0, [(REFERENCES, "doc/7", 41)]);
    provider
        .set_store(&StoreState::Restarted)
        .expect("a restart");
    let (third, _) = bind(&mut provider, "g-2", "ws-a", "p-1", &[2]);
    let answer = find(&mut provider, &third, "harbor", &[REFERENCES]);
    assert_eq!(found(&answer).0, [(REFERENCES, "doc/7", 41)]);

    assert_eq!(
        retire(&mut provider, &third, "w-4", ("doc/7", 41)),
        written("doc/7", 41)
    );
    assert_eq!(
        retire(&mut provider, &third, "w-4", ("doc/7", 41)),
        written("doc/7", 41)
    );
    let answer = find(&mut provider, &third, "harbor", &[REFERENCES]);
    assert_eq!(
        found(&answer),
        (vec![], &[report(REFERENCES, COMPLETE)][..])
    );
    assert_eq!(
        outcome(read(&mut provider, &third, "doc/7", 41)),
        ReadOutcome::Missing
    );
    let missing = WriteBody::Answered(WriteOutcome::Missing);
    assert_eq!(retire(&mut provider, &third, "w-5", ("doc/7", 41)), missing);
}

/// Under version 2 every source name but `memory` and `host_records` is an alias that the host chose, so a host of
/// today may have chosen this source's name. Its `reach` under that name still maps a workspace's memory: a Find of the
/// name answers that memory's record with its label, and a `refer` under it is denied.
///
/// A provider that takes the name for its references whatever the binding's map fails here.
#[test]
fn an_alias_that_a_reach_mapped_under_the_sources_name_stays_an_alias() {
    let mut provider = opened(ReferenceReaders::Principal, &["ws-a", "ws-b"]);
    let memory = put(
        &mut provider,
        "ws-b",
        "the harbor lantern stands by the pier",
    );
    let (bound, _) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    let reach = ReachRequest {
        request_id: "m-1".to_owned(),
        handle: bound.handle.clone(),
        sources: vec![ReachSource {
            source: REFERENCES.to_owned(),
            workspace: "ws-b".to_owned(),
            directory: None,
            existing_project: false,
        }],
    };
    let reached = provider
        .reach(&bound.gateway, &sent(reach))
        .expect("a reach")
        .body;
    assert_eq!(
        reached,
        ReachBody::Answered {
            outcome: ReachOutcome::Reached
        }
    );
    let answer = find(&mut provider, &bound, "harbor", &[REFERENCES]);
    assert_eq!(
        found(&answer).0,
        [(REFERENCES, memory.key.as_str(), memory.revision)]
    );
    let FindBody::Found { results, .. } = &answer.body else {
        panic!("{answer:?}");
    };
    assert_eq!(results[0].label, Some(Label::Inferred));
    let denied = WriteBody::Answered(WriteOutcome::Denied);
    assert_eq!(
        refer(&mut provider, &bound, "w-1", ("doc/7", 41), &["harbor"]),
        denied
    );
}

/// A provider that keeps no references does not define the form `refer`: it lists no such source and refuses a `write`
/// of that form with `malformed_request`, as a build whose decoder knows no such member refuses the line. A `retire`
/// is a form that it defines, so the same source answers it `denied`.
///
/// A provider that answers the `refer` `denied` tells a host that the binding forbids what the build does not define,
/// and fails here.
#[test]
fn a_provider_that_keeps_no_references_refuses_the_form() {
    let mut provider = ScriptedProvider::both_versions();
    provider.open(None).expect("the store opens");
    let stated = Statement::Workspace {
        workspace: "ws-a".to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&stated).expect("the workspace is stated");
    let (bound, capabilities) = bind(&mut provider, "g-1", "ws-a", "p-1", &[2]);
    assert!(
        capabilities
            .iter()
            .all(|listed| listed.source != REFERENCES)
    );
    let refused = WriteBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    assert_eq!(
        refer(&mut provider, &bound, "w-1", ("doc/7", 41), &["harbor"]),
        refused
    );
    let denied = WriteBody::Answered(WriteOutcome::Denied);
    assert_eq!(retire(&mut provider, &bound, "w-2", ("doc/7", 41)), denied);
}
