//! A note that a principal wrote for itself, and what the answers say of who wrote a record, who finds it and whom it
//! applies to, through the gateway library over the fixture daemon. Each absence stands beside the principal that is
//! served the note on the same store.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use portable_contract::{BindRequest, ReachRequest, ReachSource, ReadAnswer};
use portable_gateway::{
    Gateway, SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as,
};
use serde_json::{Value, json};

use super::scripted::{find_request, read_request};
use super::{ALPHA_ROOT, Daemon, bind_request, decoded, find, handle_of, start};

const WORKSPACE: &str = "ws-alpha";

/// The alias under which a binding of another workspace reaches [`WORKSPACE`].
const ALIAS: &str = "team";

/// Sends `statement` once for `principal` in [`WORKSPACE`], and holds the store's tip where it is not written.
async fn state(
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

fn note<'a>(name: &'a str, text: &'a str, writer: &'a str) -> SeedStatement<'a> {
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

    async fn of(mut gateway: Gateway, request: BindRequest) -> Self {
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

/// RM1, SC4: alice has five notes of her own, more than the best rows of a page asked for one, two or four results, each
/// newer than what the workspace shares. Every other reader's Finds answer as on a store without them, to the byte, and
/// Reads of their keys as a key never written; so does a binding of hers at version 1. Alice finds and reads all five, on
/// Bind's own source and through an alias.
#[tokio::test]
async fn a_principals_own_notes_change_no_answer_of_another_reader() {
    let (with, without) = (Daemon::start().await, Daemon::start().await);
    let mut own = Vec::new();
    for (daemon, has_hers) in [(&with, true), (&without, false)] {
        let shared = note("shared", "the harbor opens at six", "alice");
        let shared = state(daemon, "alice", &shared, SeedStanding::Authored).await;
        shared.expect("the workspace note is written");
        let old = note("old", "the harbor closes at ten", "agent:test");
        let old = state(daemon, "seeder", &old, SeedStanding::Unnamed).await;
        old.expect("the unnamed note is written");
        if has_hers {
            for name in ["a", "b", "c", "d", "e"] {
                let hers = note(name, "alice keeps the harbor ledger", "alice");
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
    // A scan that counted her five for bob would end at a bound of two with `scan_bound`, as hers does.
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
        let keys: BTreeSet<&str> = (answer["results"].as_array().unwrap().iter())
            .map(|result| result["key"].as_str().unwrap())
            .collect();
        let expected: BTreeSet<&str> = own.iter().map(|memory| &*memory.object_id).collect();
        assert_eq!(keys, expected);
        let read = hers.read(&own[0].object_id, 1).await;
        assert_eq!(read["content"]["summary"], "alice keeps the harbor ledger");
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
    for reader in [hers, bob, earlier] {
        reader.gateway.close().await;
    }
}

/// `value` with the members of `more` beside its own.
fn with(mut value: Value, more: &Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    members.extend(more.as_object().expect("an object").clone());
    value
}

/// RM3, I4: no statement moves a note out of its principal's scope, and each refused one writes nothing. A repeated
/// statement is answered as the first, and alice's own correction keeps her as its reader.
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
    assert_eq!(taken.expect("her correction is written").revision, 2);
    let changed = json!({"outcome": "changed", "key": first.object_id, "revision": 2});
    assert_eq!(hers.read(&first.object_id, 1).await, changed);
    let read = hers.read(&first.object_id, 2).await;
    assert_eq!(read["provenance"]["scope"], "principal", "{read}");
    assert_eq!(read["provenance"]["applies_to"], "alice", "{read}");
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
fn flagged(name: &str) -> String {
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
    let path = "eidnara/context/kernel/kernel.sqlite";
    let store = rusqlite::Connection::open(daemon.fixture.root().join(path)).unwrap();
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
        let set = "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB) WHERE object_id=?2";
        assert_eq!(store.execute(set, [&payload, &id]).unwrap(), 1);
        let scope = if standing == own {
            "principal"
        } else {
            "workspace"
        };
        let content = with(json!({"summary": shown, "rationale": ""}), names);
        planted.push((id, content, with(json!({"scope": scope}), names)));
    }
    drop(store);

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
