//! A note that a principal wrote for itself, and what the answers say of who wrote a record, who finds it and whom it
//! applies to, through the gateway library over the fixture daemon. Each absence stands beside the principal that is
//! served the note on the same store.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use portable_contract::{BindRequest, ReachRequest, ReachSource, ReadAnswer};
use portable_gateway::{
    Gateway, SeedError, SeedLine, SeedMemory, SeedStanding, SeedStatement, Written, seed_as,
};
use serde_json::{Value, json};

use super::captured::capture_for;
use super::matching::memories;
use super::memory_off::checkout;
use super::process::{place_marker, seeded};
use super::scripted::{find_request, read_request};
use super::write_effects::{Writer, pair_of, put};
use super::{ALPHA_ROOT, Daemon, bind_request, decoded, find, handle_of, start};

const WORKSPACE: &str = "ws-alpha";

/// The alias under which a binding of another workspace reaches [`WORKSPACE`].
const ALIAS: &str = "team";

/// Sends `statement` once for `principal` in [`WORKSPACE`], and holds the store's tip where it is not written.
pub(super) async fn state(
    daemon: &Daemon,
    principal: &str,
    statement: &SeedStatement<'_>,
    standing: SeedStanding,
) -> Result<Written, SeedError> {
    let (tip, ended) = (daemon.tip().await, daemon.ended_connections().await);
    let request = bind_request("s", &[1], WORKSPACE, principal);
    let answer = seed_as(&daemon.config(), &request, statement, standing).await;
    daemon.await_ended_connections(ended + 1).await;
    if answer.is_err() {
        assert_eq!(daemon.tip().await, tip, "a refused statement wrote");
    }
    answer
}

pub(super) fn note<'a>(name: &'a str, text: &'a str, writer: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer,
    }
}

/// A gateway bound for `principal` at `version`, the binding's handle, and the source under which it reaches
/// [`WORKSPACE`].
struct Reader {
    gateway: Gateway,
    handle: String,
    source: &'static str,
}

impl Reader {
    async fn bound(daemon: &Daemon, principal: &str, version: u32) -> Self {
        Self::of(
            daemon.gateway(),
            bind_request("b-1", &[version], WORKSPACE, principal),
        )
        .await
    }

    async fn of(gateway: Gateway, request: BindRequest) -> Self {
        let mut gateway = gateway.with_clock(start);
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            gateway,
            handle,
            source: "memory",
        }
    }

    /// A version 2 binding of another workspace, which reaches [`WORKSPACE`] under [`ALIAS`].
    async fn reaching(daemon: &Daemon, principal: &str) -> Self {
        let mut request = bind_request("b-1", &[2], "ws-other", principal);
        request.sources.push(ALIAS.to_owned());
        request.operations.push("reach".to_owned());
        let mut reader = Self::of(daemon.gateway(), request).await;
        let entry = ReachSource {
            source: ALIAS.to_owned(),
            workspace: WORKSPACE.to_owned(),
            directory: None,
            existing_project: false,
        };
        let reach = ReachRequest {
            request_id: "h-1".to_owned(),
            handle: reader.handle.clone(),
            sources: vec![entry],
        };
        let answer = serde_json::to_value(reader.gateway.reach(&reach).await).unwrap();
        assert_eq!(answer, json!({"request_id": "h-1", "outcome": "reached"}));
        reader.source = ALIAS;
        reader
    }

    /// The answer to a Find of `query`, as it stands on the line.
    async fn find(&self, query: &str, limit: u32) -> Vec<u8> {
        let mut request = find_request(&self.handle, query, limit, 5000);
        request.sources = vec![self.source.to_owned()];
        find(&self.gateway, &request).await
    }

    /// The answer to a Read of the pair, less its request id.
    async fn read(&self, key: &str, revision: u64) -> Value {
        let mut request = read_request(&self.handle, key, revision, 5000);
        request.source = self.source.to_owned();
        let answer: ReadAnswer = self.gateway.read(&request, start()).await;
        let mut answer = serde_json::to_value(&answer).unwrap();
        answer.as_object_mut().unwrap().remove("request_id");
        answer
    }
}

fn missing() -> Value {
    json!({"outcome": "missing"})
}

/// How a reader of the test below is bound: at a version, or at version 2 through an alias.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Bound {
    At(u32),
    Reaching,
}

/// Two workspace ids that map one directory reach one memory. A note that alice keeps for herself under the one is found
/// and read as the `memory` of her version 2 binding of the other, and bob's binding of it is served nothing. Rejects a
/// build that keeps a person's note to the id it was written under, and one that serves it to whoever maps the project.
#[tokio::test]
async fn a_principals_own_note_is_served_under_another_id_that_maps_its_project() {
    let daemon = Daemon::start().await;
    let desk = checkout(&daemon, "desk").to_str().unwrap().to_owned();
    let mapped = |version: u32, workspace: &str, principal: &str| BindRequest {
        directory: Some(desk.clone()),
        existing_project: true,
        ..bind_request("b-1", &[version], workspace, principal)
    };
    let ended = daemon.ended_connections().await;
    let text = "alice keeps the harbor ledger";
    let hers = note("own", text, "alice");
    let under_a = mapped(1, "ws-a", "alice");
    let hers = seed_as(&daemon.config(), &under_a, &hers, SeedStanding::Own).await;
    let key = hers.expect("her own note is written").object_id;
    daemon.await_ended_connections(ended + 1).await;

    for (principal, count) in [("alice", 1), ("bob", 0)] {
        let reader = Reader::of(daemon.gateway(), mapped(2, "ws-b", principal)).await;
        let answer = decoded(&reader.find("ledger", 4).await);
        let results = answer["results"].as_array().unwrap().iter();
        let served: Vec<_> = results
            .map(|result| [result["source"].clone(), result["key"].clone()])
            .collect();
        let expected = vec![[json!("memory"), json!(key)]; count];
        assert_eq!(served, expected, "{principal}: {answer}");
        let read = reader.read(&key, 1).await;
        if count == 0 {
            assert_eq!(read, missing(), "{principal}");
        } else {
            assert_eq!(read["content"]["summary"], text, "{read}");
        }
        reader.gateway.close().await;
    }
}

/// RM1, SC4: alice has six notes of her own, more than the best rows of a page of any Find here: on version 2 a page is
/// asked for one row more than the limit of one, two or four. Each is newer than what the workspace shares. Every other reader's Finds answer as on a store without them, to the byte, and
/// Reads of their keys as a key never written; so does a binding of hers at version 1. Alice finds and reads all six, on
/// Bind's own source and through an alias.
#[tokio::test]
async fn a_principals_own_notes_change_no_answer_of_another_reader() {
    let (with, without) = (Daemon::start().await, Daemon::start().await);
    let names = ["a", "b", "c", "d", "e", "f"];
    let mut own = Vec::new();
    for (daemon, has_hers) in [(&with, true), (&without, false)] {
        let shared = note("shared", "the harbor opens at six", "alice");
        let shared = state(daemon, "alice", &shared, SeedStanding::Authored).await;
        shared.expect("the workspace note is written");
        let old = note("old", "the harbor closes at ten", "agent:test");
        let old = state(daemon, "seeder", &old, SeedStanding::Unnamed).await;
        old.expect("the unnamed note is written");
        if has_hers {
            for name in names {
                let text = format!("alice keeps the harbor ledger {name}");
                let hers = note(name, &text, "alice");
                let hers = state(daemon, "alice", &hers, SeedStanding::Own).await;
                own.push(hers.expect("her own note is written"));
            }
        }
    }
    let read_by = async |daemon: &Daemon, principal: &str, bound: Bound| {
        let reader = match bound {
            Bound::Reaching => Reader::reaching(daemon, principal).await,
            Bound::At(version) => Reader::bound(daemon, principal, version).await,
        };
        let mut answers = Vec::new();
        for (query, limit) in [("harbor", 1), ("harbor", 2), ("harbor", 4), ("ledger", 4)] {
            answers.push(String::from_utf8(reader.find(query, limit).await).unwrap());
        }
        for memory in &own {
            assert_eq!(reader.read(&memory.object_id, 1).await, missing());
        }
        assert_eq!(reader.read("never-written", 1).await, missing());
        reader.gateway.close().await;
        answers
    };
    for (principal, bound) in [
        ("bob", Bound::At(2)),
        ("Alice", Bound::At(2)),
        ("bob", Bound::At(1)),
        ("alice", Bound::At(1)),
        ("bob", Bound::Reaching),
    ] {
        let answers = read_by(&with, principal, bound).await;
        assert_eq!(
            answers,
            read_by(&without, principal, bound).await,
            "{principal}, {bound:?}"
        );
        assert!(answers[2].contains("complete"), "{answers:?}");
        let found = decoded(answers[2].as_bytes())["results"].clone();
        assert_eq!(found.as_array().unwrap().len(), 2, "{principal}: {found}");
        assert!(!answers.concat().contains("applies_to"), "{answers:?}");
        assert!(!answers.concat().contains(r#""scope":"principal""#));
        if bound == Bound::At(1) {
            assert!(!answers.concat().contains("provenance"), "{answers:?}");
        }
    }
    // A scan that counted her six for bob would end at a bound of two with `scan_bound`, as hers does.
    let ended = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let mut cut = ended.clone();
    cut["outcome"] = json!("partial");
    cut["gap"] = json!("scan_bound");
    for (daemon, principal, report) in [
        (&with, "bob", &ended),
        (&without, "bob", &ended),
        (&with, "alice", &cut),
    ] {
        let bounded = daemon.gateway().with_scan_bound(2);
        let request = bind_request("b-1", &[2], WORKSPACE, principal);
        let reader = Reader::of(bounded, request).await;
        let answer = decoded(&reader.find("harbor", 4).await);
        assert_eq!(answer["sources"], json!([report]), "{principal}");
        reader.gateway.close().await;
    }
    for hers in [
        Reader::bound(&with, "alice", 2).await,
        Reader::reaching(&with, "alice").await,
    ] {
        let answer = decoded(&hers.find("ledger", 32).await);
        let results = answer["results"].as_array().unwrap();
        let keys: BTreeSet<&str> = (results.iter())
            .map(|result| result["key"].as_str().unwrap())
            .collect();
        let expected: BTreeSet<&str> = own.iter().map(|memory| &*memory.object_id).collect();
        assert_eq!((keys, results.len()), (expected, names.len()));
        for (memory, name) in own.iter().zip(names) {
            let read = hers.read(&memory.object_id, 1).await;
            let text = format!("alice keeps the harbor ledger {name}");
            assert_eq!(read["content"]["summary"], text);
        }
        hers.gateway.close().await;
    }
}

/// RM2: a version 2 result carries the scope and each stored name and none of Read's other members, a Read the same three
/// each time it is asked, and a version 1 answer holds neither name and the scope `workspace`. A correction names its own
/// writer, whoever wrote the first revision.
#[tokio::test]
async fn a_result_and_a_read_answer_the_three_stored_values() {
    let daemon = Daemon::start().await;
    let mut written = Vec::new();
    for (name, standing, expected) in [
        (
            "unnamed",
            SeedStanding::Unnamed,
            json!({"scope": "workspace"}),
        ),
        (
            "authored",
            SeedStanding::Authored,
            json!({"scope": "workspace", "author": "alice"}),
        ),
        (
            "own",
            SeedStanding::Own,
            json!({"scope": "principal", "author": "alice", "applies_to": "alice"}),
        ),
    ] {
        let text = format!("the {name} beacon");
        let memory = state(&daemon, "alice", &note(name, &text, "alice"), standing).await;
        written.push((name, memory.expect("the note is written"), expected));
    }
    let hers = Reader::bound(&daemon, "alice", 2).await;
    let bob = Reader::bound(&daemon, "bob", 2).await;
    let earlier = Reader::bound(&daemon, "alice", 1).await;
    for (
        name,
        Written {
            object_id,
            revision,
        },
        expected,
    ) in &written
    {
        let result = json!({
            "source": "memory",
            "key": object_id,
            "revision": revision,
            "label": "inferred",
        });
        let stated = with(result.clone(), &json!({"provenance": expected}));
        let provenance = |attribution: &Value| {
            let shared = json!({
                "source_kind": "assistant",
                "lineage": "eidnara_memory",
                "label": "inferred",
            });
            with(shared, attribution)
        };
        let readers: &[&Reader] = if *name == "own" {
            &[&hers]
        } else {
            &[&hers, &bob]
        };
        for reader in readers {
            let found = decoded(&reader.find(name, 4).await);
            assert_eq!(found["results"], json!([stated]), "{name}");
            for _ in 0..2 {
                let read = reader.read(object_id, *revision).await;
                assert_eq!(read["provenance"], provenance(expected), "{name}");
            }
        }
        let found = decoded(&earlier.find(name, 4).await);
        let read = earlier.read(object_id, *revision).await;
        if *name == "own" {
            assert_eq!((&found["results"], read), (&json!([]), missing()));
        } else {
            assert_eq!(found["results"], json!([result]), "{name}");
            assert_eq!(
                read["provenance"],
                provenance(&json!({"scope": "workspace"}))
            );
        }
    }
    let (_, authored, _) = &written[1];
    let correct = SeedStatement::Correct {
        predecessor: authored,
        memory: SeedMemory::tool("DECISION", "the authored beacon, moved"),
        writer: "bob",
    };
    let moved = state(&daemon, "bob", &correct, SeedStanding::Authored).await;
    moved.expect("his correction of her workspace note is written");
    let read = hers.read(&authored.object_id, 2).await;
    assert_eq!(read["provenance"]["author"], "bob", "{read}");
    let found = decoded(&hers.find("moved", 4).await);
    let by_bob = json!([{
        "source": "memory",
        "key": authored.object_id,
        "revision": 2,
        "label": "inferred",
        "provenance": {"scope": "workspace", "author": "bob"},
    }]);
    assert_eq!(found["results"], by_bob);
    for reader in [hers, bob, earlier] {
        reader.gateway.close().await;
    }
}

/// An absent `applies_to` says that the record applies to the whole workspace, and the scope alone who may read it. The
/// writers of this build, the product's capture on a route that names nobody and on one that names alice, its memory tool,
/// the seeding mode and a `write`, set the two together: a record that one of them stores with no `applies_to` is read by
/// bob, under version 1 and for a principal that the store never heard of with the same words, and one that is kept for
/// her names her and is read by nobody else. Rejects a writer that keeps a record for one principal and leaves her name
/// out, and one that names her on a record of them all, each of the three lanterns by its own key.
#[tokio::test]
async fn a_record_of_any_writer_that_names_nobody_is_read_by_the_whole_workspace() {
    for principal in [None, Some("alice")] {
        let daemon = Daemon::start().await;
        capture_for(&daemon, principal).await;
        daemon
            .plugin_put(Path::new(ALPHA_ROOT), "a tin lantern")
            .await;
        let writer = Writer::bound(&daemon, "alice", "s-1").await;
        let (velvet, _) = pair_of(&writer.write("lantern", put("a velvet lantern")).await);
        let mut lanterns = BTreeSet::from([(velvet, false)]);
        for (name, standing, is_own) in [
            ("glass", SeedStanding::Unnamed, false),
            ("paper", SeedStanding::Own, true),
        ] {
            let text = format!("a {name} lantern");
            let stated = state(&daemon, "alice", &note(name, &text, "alice"), standing).await;
            lanterns.insert((stated.expect("the note is written").object_id, is_own));
        }
        let hers = Reader::bound(&daemon, "alice", 2).await;
        let others = [("bob", 2), ("alice", 1), ("carol", 2)];
        let mut readers = Vec::new();
        for (name, version) in others {
            readers.push(Reader::bound(&daemon, name, version).await);
        }
        let (mut told, mut told_lanterns) = (BTreeSet::new(), BTreeSet::new());
        for query in ["lantern", "signing", "gateway", "plugin"] {
            let found = decoded(&hers.find(query, 32).await);
            for result in found["results"].as_array().expect("results") {
                let key = result["key"].as_str().expect("a key");
                let revision = result["revision"].as_u64().expect("a revision");
                let read = hers.read(key, revision).await;
                assert_eq!(read["outcome"], "content", "{read}");
                let named = read["provenance"].get("applies_to");
                assert_eq!(result["provenance"].get("applies_to"), named, "{read}");
                for reader in &readers {
                    let theirs = reader.read(key, revision).await;
                    match named {
                        None => assert_eq!(theirs["content"], read["content"], "{theirs}"),
                        Some(name) => assert_eq!((name, theirs), (&json!("alice"), missing())),
                    }
                }
                told.insert((query, named.is_some()));
                if query == "lantern" && read["content"]["summary"] != "a tin lantern" {
                    told_lanterns.insert((key.to_owned(), named.is_some()));
                }
            }
        }
        // Capture's records are kept for her where its route names her, and else for them all.
        let of_capture = principal.is_some();
        let expected = [
            ("gateway", of_capture),
            ("lantern", false),
            ("lantern", true),
            ("plugin", false),
            ("signing", of_capture),
        ];
        assert_eq!(told, BTreeSet::from(expected));
        assert_eq!(told_lanterns, lanterns);
        hers.gateway.close().await;
        for reader in readers {
            reader.gateway.close().await;
        }
    }
}

/// `value` with the members of `more` beside its own.
fn with(mut value: Value, more: &Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    members.extend(more.as_object().expect("an object").clone());
    value
}

/// RM3, I4: no statement moves a note out of its principal's scope, and each refused one writes nothing. A repeated
/// statement is answered as the first, and under another standing it is no replay but a record of its own. Alice's own
/// correction keeps her as its reader.
#[tokio::test]
async fn a_correction_that_would_change_a_records_reader_is_refused() {
    let daemon = Daemon::start().await;
    let text = "alice wants her summaries in french";
    let put = note("preference", text, "alice");
    let first = state(&daemon, "alice", &put, SeedStanding::Own).await;
    let first = first.expect("her own note is written");
    let tip = daemon.tip().await;
    let again = state(&daemon, "alice", &put, SeedStanding::Own).await;
    assert_eq!(again.as_ref(), Ok(&first), "a repeated statement");
    assert_eq!(daemon.tip().await, tip, "a repeated statement wrote");
    let shared = note("tea", "the crew takes its tea at four", "alice");
    let mut keys = BTreeSet::new();
    for standing in [
        SeedStanding::Unnamed,
        SeedStanding::Authored,
        SeedStanding::Own,
    ] {
        let written = state(&daemon, "alice", &shared, standing).await;
        keys.insert(written.expect("it is written").object_id);
    }
    assert_eq!(
        keys.len(),
        3,
        "one name in each standing is a record of its own"
    );
    for standing in [SeedStanding::Authored, SeedStanding::Own] {
        let another = note("tea", "the crew takes its tea at five", "bob");
        let tip = daemon.tip().await;
        let request = bind_request("s", &[1], WORKSPACE, "alice");
        let answer = seed_as(&daemon.config(), &request, &another, standing).await;
        assert_eq!(daemon.tip().await, tip);
        let refused = SeedError::Rejected("writer_not_the_principal".to_owned());
        assert_eq!(answer, Err(refused), "{standing:?}");
    }
    let correct = |writer| SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", "alice wants her summaries in german"),
        writer,
    };
    let rejected = |word: &str| Err(SeedError::Rejected(format!("invalid: {word}")));
    for (principal, standing, word) in [
        ("alice", SeedStanding::Authored, "invalid_input"),
        ("alice", SeedStanding::Unnamed, "not_found"),
        ("bob", SeedStanding::Own, "not_found"),
        ("bob", SeedStanding::Authored, "not_found"),
    ] {
        let answer = state(&daemon, principal, &correct(principal), standing).await;
        assert_eq!(answer, rejected(word), "{principal}, {standing:?}");
    }
    let hers = Reader::bound(&daemon, "alice", 2).await;
    let read = hers.read(&first.object_id, 1).await;
    assert_eq!(read["content"]["summary"], text, "{read}");
    let taken = state(&daemon, "alice", &correct("alice"), SeedStanding::Own).await;
    let second = taken.expect("her correction is written");
    assert_eq!(second.revision, 2);
    let changed = json!({"outcome": "changed", "key": first.object_id, "revision": 2});
    assert_eq!(hers.read(&first.object_id, 1).await, changed);
    let read = hers.read(&first.object_id, 2).await;
    assert_eq!(read["provenance"]["scope"], "principal", "{read}");
    assert_eq!(read["provenance"]["applies_to"], "alice", "{read}");
    // A retirement names the record alone. A route that names nobody does not reach her note, and her own route
    // retires it with no word of `own`.
    let retire = SeedStatement::Retire {
        memory: &second,
        writer: "alice",
    };
    let nobodys = state(&daemon, "alice", &retire, SeedStanding::Unnamed).await;
    assert_eq!(nobodys, rejected("not_found"));
    let found = decoded(&hers.find("german", 4).await);
    assert_eq!(found["results"][0]["key"], first.object_id, "{found}");
    let retired = state(&daemon, "alice", &retire, SeedStanding::Authored).await;
    retired.expect("her route retires her own note");
    let found = decoded(&hers.find("german", 4).await);
    assert_eq!(found["results"], json!([]), "{found}");
    hers.gateway.close().await;
}

/// The daemon takes no principal with a NUL, so a Bind that would be of version 2 is malformed with one, ahead of
/// `already_bound`, and one of version 1, whose route names no principal, is bound.
#[tokio::test]
async fn a_bind_of_version_2_takes_no_nul_in_its_principal() {
    let daemon = Daemon::start().await;
    let malformed = json!({"request_id": "b-1", "refusal": "malformed_request"});
    let mut gateway = daemon.gateway();
    for versions in [&[2][..], &[1, 2]] {
        let request = bind_request("b-1", versions, WORKSPACE, "al\0ice");
        let answer = gateway.bind(&request).await;
        assert_eq!(serde_json::to_value(&answer).unwrap(), malformed);
        let (config, note) = (daemon.config(), note("n", "a text", "al\0ice"));
        let answer = seed_as(&config, &request, &note, SeedStanding::Authored).await;
        let refused = SeedError::Refused(portable_contract::Refusal::MalformedRequest);
        assert_eq!(answer, Err(refused));
    }
    let earlier = gateway
        .bind(&bind_request("b-1", &[1], WORKSPACE, "al\0ice"))
        .await;
    handle_of(&earlier);
    let second = gateway
        .bind(&bind_request("b-1", &[2], WORKSPACE, "al\0ice"))
        .await;
    assert_eq!(serde_json::to_value(&second).unwrap(), malformed);
    gateway.close().await;
}

/// A name in which this build's scanner finds a secret, invented here.
pub(super) fn flagged(name: &str) -> String {
    format!("{name} GPG_PASSPHRASE={}", ["lantern", "!kq7-9"].concat())
}

/// On a route whose principal the scan flags, `kernel.commit` answers an insert and a correction `invalid` with
/// `invalid_input` and writes nothing.
#[tokio::test]
async fn a_memory_in_a_name_that_holds_a_secret_is_refused() {
    let daemon = Daemon::start().await;
    let name = flagged("alice");
    let rejected = Err(SeedError::Rejected("invalid: invalid_input".to_owned()));
    for standing in [SeedStanding::Authored, SeedStanding::Own] {
        let answer = state(&daemon, &name, &note("n", "a text", &name), standing).await;
        assert_eq!(answer, rejected, "{standing:?}");
    }
    let written = note("n", "a text", "alice");
    let written = state(&daemon, "alice", &written, SeedStanding::Authored).await;
    let written = written.expect("a note under a clean name");
    let correct = SeedStatement::Correct {
        predecessor: &written,
        memory: SeedMemory::tool("DECISION", "another text"),
        writer: &name,
    };
    let answer = state(&daemon, &name, &correct, SeedStanding::Authored).await;
    assert_eq!(answer, rejected);
}

/// Stores `payload` as the decision's of the object `id`, beside the kernel's write.
pub(super) fn plant(daemon: &Daemon, id: &str, payload: &str) {
    let path = "eidnara/context/kernel/kernel.sqlite";
    let store = rusqlite::Connection::open(daemon.fixture.root().join(path)).unwrap();
    let set = "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB) WHERE object_id=?2";
    assert_eq!(store.execute(set, [payload, id]).unwrap(), 1);
}

/// An earlier build's scanner can have stored a name that this one flags, as a text. The gateway and each kind of page
/// answer the text masked and both names to the byte, beside a text that holds a secret and beside one that holds none.
/// Each of the three values is answered as stored: the scope is the row's own, also where the stored `applies_to` does
/// not agree with it, as no statement of this build writes one.
#[tokio::test]
async fn stored_names_are_answered_unmasked_beside_a_masked_text() {
    let daemon = Daemon::start().await;
    let (author, applies_to) = (flagged("alice"), flagged("the crew"));
    let both = json!({"author": author, "applies_to": applies_to});
    let shown = "a beacon rule GPG_PASSPHRASE=<REDACTED:password>";
    let (own, shared) = (SeedStanding::Own, SeedStanding::Authored);
    let mut planted = Vec::new();
    for (name, is_flagged, standing, names) in [
        ("clean", false, own, &both),
        ("holding", true, own, &both),
        ("nameless", false, own, &json!({})),
        ("shared", true, shared, &json!({"applies_to": applies_to})),
    ] {
        let hers = note(name, "a beacon rule", "alice");
        let hers = state(&daemon, "alice", &hers, standing).await;
        let id = hers.expect("the note is written").object_id;
        let (summary, shown) = if is_flagged {
            (flagged("a beacon rule"), shown)
        } else {
            ("a beacon rule".to_owned(), "a beacon rule")
        };
        let [author, applies_to] = ["author", "applies_to"].map(|member| {
            let value = names.get(member);
            value.map_or(String::new(), |value| format!(r#","{member}":{value}"#))
        });
        let summary = json!(summary);
        let payload = format!(r#"{{"summary":{summary},"rationale":""{author}{applies_to}}}"#);
        plant(&daemon, &id, &payload);
        let scope = if standing == own {
            "principal"
        } else {
            "workspace"
        };
        let content = with(json!({"summary": shown, "rationale": ""}), names);
        planted.push((id, content, with(json!({"scope": scope}), names)));
    }
    for (principal, served) in [("alice", &planted[..]), ("bob", &planted[3..])] {
        let reader = Reader::bound(&daemon, principal, 2).await;
        let found = decoded(&reader.find("beacon", 8).await);
        let found: BTreeMap<&str, &Value> = (found["results"].as_array().unwrap().iter())
            .map(|result| (result["key"].as_str().unwrap(), &result["provenance"]))
            .collect();
        let expected = served.iter().map(|(id, _, stated)| (&**id, stated));
        assert_eq!(found, expected.collect(), "{principal}");
        for (id, content, stated) in served {
            let read = reader.read(id, 1).await;
            assert_eq!(read["content"]["summary"], content["summary"]);
            for name in ["scope", "author", "applies_to"] {
                assert_eq!(read["provenance"].get(name), stated.get(name), "{read}");
            }
        }
        reader.gateway.close().await;
    }

    let root = Path::new(ALPHA_ROOT);
    let mut identity = super::route_identity(root, "opencode", "reader");
    identity.principal = Some("alice".to_owned());
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route: ClientRoute = daemon.client.open_route(target, identity).await.unwrap();
    let ids: Vec<&String> = planted.iter().map(|(id, ..)| id).collect();
    for (asks, count) in [
        (json!({}), 4),
        (json!({"object_ids": ids}), 4),
        (json!({"matching": "beacon", "decisions_of": "memory"}), 4),
        (
            json!({"matching": "beacon", "decisions_of": "memory", "top": 1}),
            1,
        ),
    ] {
        let request = with(
            super::read_request(root, "reader", "explicit_search", None),
            &asks,
        );
        let page = super::request_json(&daemon.client, route, request).await;
        let rows = page["rows"].as_array().unwrap_or_else(|| panic!("{page}"));
        let served: BTreeSet<&str> = (rows.iter())
            .map(|row| {
                let id = row["object"]["object_id"].as_str().unwrap();
                let content = planted.iter().find(|(planted, ..)| planted == id);
                let (_, content, _) = content.expect("a planted row");
                assert_eq!(row["decision"]["payload"], *content, "{asks}");
                id
            })
            .collect();
        assert_eq!((rows.len(), served.len()), (count, count), "{asks}");
    }
}

/// A client takes no line that holds a name of no bytes or of more than 256. The daemon's route stores none, so the rows
/// are planted: under version 2 a Find leaves them out and says so, and their Reads answer `missing` at every revision;
/// under version 1, which is sent no name, they are served.
#[tokio::test]
async fn a_record_with_a_stored_name_out_of_its_bounds_is_served_by_version_1_alone() {
    let daemon = Daemon::start().await;
    let (longest, past) = ("n".repeat(256), "n".repeat(257));
    let mut fitting = BTreeSet::new();
    let mut every = BTreeSet::new();
    for (name, member, value) in [
        ("longest", "author", &*longest),
        ("past", "author", &past),
        ("shortest", "applies_to", "n"),
        ("none", "applies_to", ""),
    ] {
        let shared = note(name, "a beacon rule", "alice");
        let shared = state(&daemon, "alice", &shared, SeedStanding::Unnamed).await;
        let id = shared.expect("the note is written").object_id;
        let payload =
            format!(r#"{{"summary":"a beacon rule","rationale":"","{member}":"{value}"}}"#);
        plant(&daemon, &id, &payload);
        if (1..=256).contains(&value.len()) {
            fitting.insert(id.clone());
        }
        every.insert(id);
    }
    let cut = json!({"source": "memory", "outcome": "partial", "gap": "read_interrupted", "freshness": "current"});
    let whole = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    for (version, served, report) in [(2, &fitting, cut), (1, &every, whole)] {
        let reader = Reader::bound(&daemon, "bob", version).await;
        let found = decoded(&reader.find("beacon", 8).await);
        let keys: BTreeSet<String> = (found["results"].as_array().unwrap().iter())
            .map(|result| result["key"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!((&keys, &found["sources"][0]), (served, &report));
        for id in &every {
            let read = reader.read(id, 1).await;
            let is_served = read["outcome"] == "content";
            assert_eq!(is_served, served.contains(id), "version {version}: {read}");
            assert!(is_served || reader.read(id, 7).await == missing());
        }
        reader.gateway.close().await;
    }
}

/// A line with an `author` corrects and retires no memory that the whole workspace reads, one in the author's own name
/// among them, unless the memory is of the memory tool's lineage, and a refused line writes nothing. A line that names
/// nobody is taken on any lineage.
#[tokio::test]
async fn a_seeding_line_with_an_author_rewrites_no_note_of_another_lineage() {
    let daemon = Daemon::start().await;
    let managed = place_marker(&daemon);
    let send = async |write: Value, author: Option<&str>| {
        let ended = daemon.ended_connections().await;
        let more = author.map_or(json!({}), |author| json!({"author": author}));
        let line = with(json!({"workspace": WORKSPACE, "write": write}), &more);
        let line: SeedLine = serde_json::from_value(line).unwrap();
        let answer = line.seed(&daemon.config(), &managed).await;
        daemon.await_ended_connections(ended + 1).await;
        answer
    };
    let bob = Reader::bound(&daemon, "bob", 2).await;
    for (lineage, taken_by) in [("house", None), ("eidnara_memory", Some("alice"))] {
        let memory = |summary: &str| {
            json!({"category": "DECISION", "summary": summary, "rationale": "",
                "source_kind": "assistant", "lineage": lineage})
        };
        let put = json!({"put": {"name": lineage, "memory": memory("the first beacon")}});
        let first = send(put, Some("alice")).await.expect("it is written");
        let correct =
            json!({"correct": {"predecessor": &first, "memory": memory("the second beacon")}});
        if taken_by.is_none() {
            let tip = daemon.tip().await;
            let retire = json!({"retire": {"memory": &first}});
            for write in [&correct, &retire] {
                let answer = send(write.clone(), Some("alice")).await;
                let refused = SeedError::Rejected("invalid: admission_policy".to_owned());
                assert_eq!(answer, Err(refused), "{write}");
            }
            assert_eq!(daemon.tip().await, tip, "a refused line wrote");
        }
        let second = send(correct, taken_by).await.expect(lineage);
        let found = decoded(&bob.find("second", 4).await);
        let result = &found["results"][0];
        let as_found = json!({"object_id": result["key"], "revision": result["revision"]});
        let key = json!({"object_id": first.object_id, "revision": 2});
        assert_eq!(as_found, key, "{found}");
        // The older print and the pair that Find gives name the row that has ended. With an `author` each is refused for
        // the lineage where the rule holds, and not as one that is gone.
        let named = if taken_by.is_none() {
            "admission_policy"
        } else {
            "not_found"
        };
        let third = memory("the third beacon");
        let tip = daemon.tip().await;
        for write in [
            json!({"retire": {"memory": &first}}),
            json!({"retire": {"memory": as_found}}),
            json!({"correct": {"predecessor": as_found, "memory": third}}),
        ] {
            for (author, word) in [(Some("alice"), named), (None, "not_found")] {
                let refused = Err(SeedError::Rejected(format!("invalid: {word}")));
                assert_eq!(send(write.clone(), author).await, refused, "{write}");
            }
        }
        assert_eq!(daemon.tip().await, tip, "a refused line wrote");
        let retire = json!({"retire": {"memory": &second}});
        send(retire, taken_by).await.expect(lineage);
        let found = decoded(&bob.find("second", 4).await);
        let whole = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
        assert_eq!((&found["results"], &found["sources"]), (&json!([]), &whole));
    }
    bob.gateway.close().await;
}

/// A line of the seeding mode writes in its author's name, and with `own` for that principal alone. One that is `own` and
/// names nobody, decoded past the line's own check, writes nothing.
#[tokio::test]
async fn a_seeding_line_names_its_author_and_its_reader() {
    let daemon = Daemon::start().await;
    let managed = place_marker(&daemon);
    let line = |name: &str, more: Value| {
        let memory = json!({
            "category": "DECISION",
            "summary": format!("the {name} beacon"),
            "rationale": "",
            "source_kind": "assistant",
            "lineage": "eidnara_memory",
        });
        let put = json!({"put": {"name": name, "memory": memory}});
        with(json!({"workspace": WORKSPACE, "write": put}), &more)
    };
    let authored = line("authored", json!({"author": "alice"}));
    let own = line("own", json!({"author": "alice", "own": true}));
    for line in [&authored, &own] {
        seeded(&daemon, &line.to_string()).await;
    }
    let tip = daemon.tip().await;
    let nobodys: SeedLine = serde_json::from_value(line("n", json!({"own": true}))).unwrap();
    let refused = "the statement is its author's own and names no author".to_owned();
    let answer = nobodys.seed(&daemon.config(), &managed).await;
    assert_eq!(answer, Err(SeedError::Rejected(refused)));
    assert_eq!(daemon.tip().await, tip);
    let shared = json!({"scope": "workspace", "author": "alice"});
    let hers = json!({"scope": "principal", "author": "alice", "applies_to": "alice"});
    for (principal, stated) in [("alice", vec![&hers, &shared]), ("bob", vec![&shared])] {
        let reader = Reader::bound(&daemon, principal, 2).await;
        let found = decoded(&reader.find("beacon", 4).await);
        let results = found["results"].as_array().unwrap().iter();
        let found: Vec<&Value> = results.map(|result| &result["provenance"]).collect();
        assert_eq!(found, stated, "{principal}");
        reader.gateway.close().await;
    }
}

/// A Find whose only match is a record that stands out of the order of the store's commits serves it and reports
/// `complete`, for each reader it is visible to, both while the daemon that another program moved the record under still
/// runs and behind a restart. Alice has records of her own beside the workspace's, so her walk reads two scopes, and
/// bob reads the workspace's alone. Of each scope an old record is put over the rows of every newer one but its
/// newest, and then one of the newest commits under the rows of every older one. The store holds more records than
/// one page's walk tests (8,192), so either record stands behind a page's bound: a walk by the scopes' rows that rests
/// on their order leaves it out, with no sign.
#[tokio::test]
async fn a_record_out_of_the_order_of_its_commits_is_found_by_each_reader_it_is_visible_to() {
    let mut daemon = Daemon::start().await;
    let own = [SeedStanding::Authored, SeedStanding::Own];
    let mut records = Vec::new();
    for (age, words) in [
        ("old", ["quartz", "onyx"]),
        ("new", ["beryl", "opal"]),
        ("newest", ["topaz", "garnet"]),
    ] {
        for (word, standing) in words.into_iter().zip(own) {
            let text = format!("the {word} is {age}");
            let written = state(&daemon, "alice", &note(word, &text, "alice"), standing).await;
            records.push((age, word, written.expect("the record is written").object_id));
        }
        if age == "old" {
            memories(&daemon, 0..8_448, 256, |_| "a filler".to_owned()).await;
        }
    }
    let change = |daemon: &Daemon, sql: &str| {
        let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
        assert!(store.execute(sql, []).unwrap() > 0, "{sql}");
    };
    // Ten times each rowid leaves room between two rows, and their order as it was.
    change(&daemon, "UPDATE decisions SET rowid=-10*rowid");
    change(&daemon, "UPDATE decisions SET rowid=-rowid");
    for (index, (age, word, id)) in records.iter().enumerate().take(4) {
        let place = match *age {
            "old" => "(SELECT MAX(d.rowid)-5 FROM decisions d WHERE d.scope_id=decisions.scope_id)",
            _ => "-1",
        };
        let row: i64 = rusqlite::Connection::open(daemon.kernel_file())
            .unwrap()
            .query_row(
                "SELECT rowid FROM decisions WHERE object_id=?1",
                [id],
                |row| row.get(0),
            )
            .unwrap();
        let of_it = format!("WHERE object_id='{id}'");
        change(
            &daemon,
            &format!("UPDATE decisions SET rowid={place} {of_it}"),
        );
        for restarted in [false, true] {
            if restarted {
                daemon = Daemon::start_over(daemon.into_state().await).await;
            }
            // Each second record is alice's own.
            for principal in &["alice", "bob"][..2 - index % 2] {
                let reader = Reader::bound(&daemon, principal, 2).await;
                let answer = decoded(&reader.find(word, 4).await);
                let what = format!("{word}, {principal}, restarted: {restarted}: {answer}");
                assert_eq!(answer["sources"][0]["outcome"], "complete", "{what}");
                assert_eq!(answer["results"][0]["key"], **id, "{what}");
                assert_eq!(answer["results"].as_array().unwrap().len(), 1, "{what}");
                reader.gateway.close().await;
            }
        }
        change(
            &daemon,
            &format!("UPDATE decisions SET rowid={row} {of_it}"),
        );
        daemon = Daemon::start_over(daemon.into_state().await).await;
    }
}
