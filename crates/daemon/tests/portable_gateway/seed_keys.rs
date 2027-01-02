//! What names a seeded record: the project's root, the statement's standing and the name, and no session. And what a
//! statement answers on a store that a build seeded whose keys held the session.

use std::path::Path;

use daemon::kernel_route_fixtures::commit_request;
use portable_contract::BindRequest;
use portable_gateway::{
    SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed, seed_as,
};
use serde_json::{Value, json};

use super::{ALPHA_ROOT, Daemon, bind_request, request_json};

/// A Put of the memory `m` with `text`.
fn note<'a>(text: &'a str, writer: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("DECISION", text),
        writer,
    }
}

/// A later host session's equal statement is the first one, in each standing and of each kind, also once the memory is
/// retired. One with another text is a reused key, and a retirement that gives another revision of a retired memory is
/// refused. Two principals who write one name unnamed share its key, so equal texts under two writers are refused; in
/// their own names each has a record.
#[tokio::test]
async fn a_name_is_one_record_across_host_sessions() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    let by = |principal, host_session: &str| BindRequest {
        host_session: host_session.to_owned(),
        ..bind_request("s", &[1], "ws-alpha", principal)
    };
    let mut ids = Vec::new();
    for standing in [
        SeedStanding::Unnamed,
        SeedStanding::Authored,
        SeedStanding::Own,
    ] {
        let first = seed_as(&config, &by("p-1", "s-1"), &note("kept", "p-1"), standing).await;
        let first = first.expect("the first send");
        let tip = daemon.tip().await;
        let again = seed_as(&config, &by("p-1", "s-2"), &note("kept", "p-1"), standing).await;
        assert_eq!(again.as_ref(), Ok(&first), "{standing:?}");
        let other = seed_as(&config, &by("p-1", "s-2"), &note("other", "p-1"), standing).await;
        assert_eq!(other, reused, "{standing:?}");
        assert_eq!(daemon.tip().await, tip, "{standing:?}");

        let send = async |session, statement: &SeedStatement<'_>| {
            seed_as(&config, &by("p-1", session), statement, standing).await
        };
        let correct = SeedStatement::Correct {
            predecessor: &first,
            memory: SeedMemory::tool("DECISION", "corrected"),
            writer: "p-1",
        };
        let second = send("s-1", &correct).await.expect("the correction");
        let retire = |memory| SeedStatement::Retire {
            memory,
            writer: "p-1",
        };
        let retired = send("s-1", &retire(&second)).await;
        assert_eq!(retired.as_ref(), Ok(&second), "{standing:?}");
        let tip = daemon.tip().await;
        assert_eq!(send("s-2", &correct).await, retired, "{standing:?}");
        assert_eq!(send("s-2", &retire(&second)).await, retired, "{standing:?}");
        let ahead = Written {
            revision: second.revision + 1,
            ..second.clone()
        };
        let not_found = Err(SeedError::Rejected("invalid: not_found".to_owned()));
        assert_eq!(
            send("s-2", &retire(&ahead)).await,
            not_found,
            "{standing:?}"
        );
        assert_eq!(daemon.tip().await, tip, "{standing:?}");
        ids.push(first.object_id);
    }
    let unnamed = seed(&config, &by("p-2", "s-1"), &note("kept", "p-2")).await;
    assert_eq!(unnamed, reused);
    let standing = SeedStanding::Authored;
    let authored = seed_as(&config, &by("p-2", "s-1"), &note("kept", "p-2"), standing).await;
    ids.push(authored.expect("a second author's record").object_id);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4, "{ids:?}");
}

/// Sends `operation` under `(key, digest)` as an earlier build's seeding mode did, for the project of `ws-alpha`.
async fn apply(daemon: &Daemon, (key, digest): (&str, &str), operation: Value) {
    let root = Path::new(ALPHA_ROOT);
    let route = daemon.route(root, "cli", "earlier").await;
    let mut request = commit_request(root, "earlier", key, vec![operation], vec![]);
    request["intent"]["request_digest"] = json!(digest);
    request["intent"]["actor"] = json!("agent:test");
    let answer = request_json(&daemon.client, route, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// What an earlier build stored under `key`, with ids from the key alone.
fn spec(key: &str, summary: &str, revision: u64) -> Value {
    json!({
        "decision_id": format!("dec_{}", &key[..32]),
        "object_id": format!("mem_{}", &key[..32]),
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": revision,
    })
}

/// The keys and digests of a Put of `m` and a Correct of it in `ws-alpha`, by the build that took a Put's ids from its key
/// and gave a Correct the next revision: worked outside this crate, as the unit test of the keys says.
const COUNTED: [(&str, &str); 2] = [
    (
        "883e714f24d6fec8017bf62d6a0eab895f04780d66092c39fc4110746c7c8d8c",
        "371705626df04fbc4c86235018aeea5594cc51e2fd4a4253c5a411781231b5a4",
    ),
    (
        "19f168edaeac08fed5d0c4983a5f0d15e815a59d2f43aede4fa62373a5902fd7",
        "717faadb86b8e341712558152050f985b817de130aae11c90d457d109005285a",
    ),
];

/// A Put and a Correct that an earlier build applied print what that build printed when they are sent again, and write
/// nothing. With another text each is a reused key. Rejects a build that knows its own commits alone.
#[tokio::test]
async fn a_statement_that_a_counting_build_applied_prints_what_it_printed() {
    let daemon = Daemon::start().await;
    let request = bind_request("s", &[1], "ws-alpha", "p-1");
    let [first, second] = [(0, 1), (1, 2)].map(|(at, revision): (usize, u64)| Written {
        object_id: format!("mem_{}", &COUNTED[at].0[..32]),
        revision,
    });
    let insert = json!({"op": "insert_decision", "spec": spec(COUNTED[0].0, "kept", 1)});
    apply(&daemon, COUNTED[0], insert).await;
    let correct = json!({"op": "supersede_decision", "replaced_object_id": first.object_id,
        "spec": spec(COUNTED[1].0, "kept, corrected", 2)});
    apply(&daemon, COUNTED[1], correct).await;
    let tip = daemon.tip().await;
    let corrected = |text| SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    for (statement, said) in [
        (note("kept", "agent:test"), Ok(first.clone())),
        (corrected("kept, corrected"), Ok(second)),
        (note("other", "agent:test"), reused.clone()),
        (corrected("other"), reused),
    ] {
        assert_eq!(seed(&daemon.config(), &request, &statement).await, said);
    }
    assert_eq!(daemon.tip().await, tip);
}

/// The keys and digests that the build whose keys held the session gave a Put of `m`, a Correct of it and a Retire of
/// that, in `ws-alpha` for `p-1` and `s-1`: the vectors its unit test pinned, worked with `sha256sum`.
const EARLIER: [(&str, &str); 3] = [
    (
        "0cd4c03f0573ea9d873c072c8ef3240595da737c675e0979594fe7a24935a43a",
        "960c2f872c4691b5bbd00fd8e9077031f2fc104841987a9fcfb8a7a4a4e836a1",
    ),
    (
        "8d914a436e4832da72f4617d5c3f6f8126d6620b394aae7dc56090abb9eb1edf",
        "e9d36c50f198b151216a5e071e0c41a980ff3624663fd74976f9c2a40ca67828",
    ),
    (
        "108776ffc92674ab725acd63b65fd9080a036225f18fd85cbac47566cf6aea77",
        "26754d318630e6733214a7c32f239c99509eac68e1a1dcba9a4a1f357deaed22",
    ),
];

/// On a store that the earlier build seeded, a Put of a name writes a second memory and the first stays as it is, once
/// and no more; a Correct and a Retire that the earlier build applied are refused when they are sent again, and write
/// nothing.
#[tokio::test]
async fn a_statement_that_an_earlier_build_applied_writes_at_most_one_second_memory() {
    let daemon = Daemon::start().await;
    let (config, root) = (daemon.config(), Path::new(ALPHA_ROOT));
    let request = bind_request("s", &[1], "ws-alpha", "p-1");
    let earlier = |at: usize| format!("mem_{}", &EARLIER[at].0[..32]);
    let apply = async |at: usize, operation| apply(&daemon, EARLIER[at], operation).await;
    let spec = |at: usize, summary: &str| spec(EARLIER[at].0, summary, at as u64 + 1);
    apply(0, json!({"op": "insert_decision", "spec": spec(0, "kept")})).await;
    let row = async |id: &str| {
        let row = daemon.row(root, id).await.expect("the memory");
        (row["object"].clone(), row["decision"].clone())
    };
    let stored = row(&earlier(0)).await;
    let put = note("kept", "agent:test");
    let second = seed(&config, &request, &put)
        .await
        .expect("a second memory");
    assert_ne!(second.object_id, earlier(0));
    assert_eq!(row(&earlier(0)).await, stored);
    let (object, decision) = row(&second.object_id).await;
    assert_eq!(object["source_revision"], 1);
    assert_eq!(decision, stored.1);
    let tip = daemon.tip().await;
    assert_eq!(seed(&config, &request, &put).await, Ok(second));
    assert_eq!(daemon.tip().await, tip);

    let correct = json!({
        "op": "supersede_decision",
        "replaced_object_id": earlier(0),
        "spec": spec(1, "kept, corrected"),
    });
    apply(1, correct).await;
    let written = |at: usize| Written {
        object_id: earlier(at),
        revision: at as u64 + 1,
    };
    let (predecessor, retired) = (written(0), written(1));
    apply(2, json!({"op": "retire_decision", "object_id": earlier(1)})).await;
    let tip = daemon.tip().await;
    let correct = SeedStatement::Correct {
        predecessor: &predecessor,
        memory: SeedMemory::tool("DECISION", "kept, corrected"),
        writer: "agent:test",
    };
    let retire = SeedStatement::Retire {
        memory: &retired,
        writer: "agent:test",
    };
    let refused = Err(SeedError::Rejected("invalid: not_found".to_owned()));
    assert_eq!(seed(&config, &request, &correct).await, refused);
    assert_eq!(seed(&config, &request, &retire).await, refused);
    assert_eq!(daemon.tip().await, tip, "a refused statement wrote");
}
