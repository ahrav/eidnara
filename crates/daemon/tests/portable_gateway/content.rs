//! A prototype against the fixture daemon: a Find that carries `content_bytes` has its results' records attached.
//! The record a result carries is the one a Read of the result's key and revision answers, the Find makes the daemon
//! calls it makes without the member, a record is attached while it fits what is left of the budget, and a gateway
//! not started for it answers as release 1 does.
//!
//! The byte counts are worked by hand from the seeded text: a record counts its category `DECISION` (8 bytes), its
//! source kind `assistant` (9), its lineage `eidnara_memory` (14), its summary and its rationale.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use portable_contract::{BindBody, FindRequest, ReadAnswer, ReadRequest};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Route, Rows, SeedMemory, SeedStatement, Unreachable, Wire,
};
use serde_json::{Value, json};

use super::{Daemon, bind_request, decoded, find, handle_of, seeded, start};

/// The older memory: 8 + 9 + 14 + 10 + 0 = 41 bytes.
const SMALL_SUMMARY: &str = "alpha beta";

/// The newer memory's rationale; its summary is `alpha beta ` and 100 `z`, 111 bytes: 8 + 9 + 14 + 111 + 7 = 149.
const LARGE_RATIONALE: &str = "because";

fn large_summary() -> String {
    format!("alpha beta {}", "z".repeat(100))
}

/// The wire, counting the calls of `kernel.read` and `kernel.chain` that pass through it.
struct Counted {
    wire: Wire,
    calls: Arc<AtomicUsize>,
}

impl Seam for Counted {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        self.wire.open(root, session).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.wire.read(route, rows, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.wire.chain(route, ids, limit).await
    }
}

/// The two memories of `ws-alpha`: the small one first, so the large one is newer and ranks ahead of it.
async fn two_memories(daemon: &Daemon) {
    let small = SeedStatement::Put {
        name: "small",
        memory: SeedMemory::tool("DECISION", SMALL_SUMMARY),
        writer: "agent:test",
    };
    seeded(daemon, "ws-alpha", &small).await;
    let summary = large_summary();
    let large = SeedStatement::Put {
        name: "large",
        memory: SeedMemory {
            rationale: LARGE_RATIONALE,
            ..SeedMemory::tool("DECISION", &summary)
        },
        writer: "agent:test",
    };
    seeded(daemon, "ws-alpha", &large).await;
}

/// A gateway on the counted wire, started to attach content or not, bound to `ws-alpha`.
struct Bound {
    gateway: Gateway<Counted>,
    handle: String,
    /// The capabilities the Bind answered, as JSON.
    capabilities: Value,
    calls: Arc<AtomicUsize>,
}

impl Bound {
    /// The calls the gateway sent the daemon since the count was last taken.
    fn calls(&self) -> usize {
        self.calls.swap(0, Ordering::SeqCst)
    }
}

async fn bound(daemon: &Daemon, find_content: bool) -> Bound {
    let calls = Arc::new(AtomicUsize::new(0));
    let seam = Counted {
        wire: Wire::at(&daemon.fixture.connection_file()),
        calls: Arc::clone(&calls),
    };
    let gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
    let mut gateway = if find_content {
        gateway.with_find_content()
    } else {
        gateway
    };
    let answer = gateway
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let BindBody::Bound { capabilities, .. } = &answer.body else {
        panic!("Bind was refused");
    };
    let capabilities = serde_json::to_value(capabilities).unwrap();
    Bound {
        handle: handle_of(&answer),
        gateway,
        capabilities,
        calls,
    }
}

fn find_request(handle: &str, content_bytes: Option<u32>) -> FindRequest {
    FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: "alpha beta".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 8,
        deadline_ms: 5000,
        candidates: None,
        content_bytes,
    }
}

/// The results of a Find of both memories with `content_bytes`, which reports `complete`.
async fn results(
    gateway: &Gateway<Counted>,
    handle: &str,
    content_bytes: Option<u32>,
) -> Vec<Value> {
    let answer = decoded(&find(gateway, &find_request(handle, content_bytes)).await);
    assert_eq!(
        answer["sources"],
        json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]),
        "{answer}"
    );
    answer["results"].as_array().expect("results").clone()
}

/// A Find with `content_bytes` returns the results of the same Find without it, each with the `content` and the
/// `provenance` that a Read of its key and revision answers, and sends the daemon the calls the plain Find sends;
/// each Read sends two more. An implementation that reads each result's record with calls of its own, or that
/// attaches the scanned row's text in place of the head's that Read serves, fails here.
#[tokio::test]
async fn a_find_that_asks_for_content_carries_what_read_answers_and_makes_no_further_call() {
    let daemon = Daemon::start().await;
    two_memories(&daemon).await;
    let bound = bound(&daemon, true).await;
    let (gateway, handle) = (&bound.gateway, bound.handle.as_str());
    assert_eq!(
        bound.capabilities,
        json!([{"source": "memory", "operations": ["find", "read"], "content": true}])
    );
    bound.calls();
    let plain = results(gateway, handle, None).await;
    let plain_calls = bound.calls();
    let with_content = results(gateway, handle, Some(2 * 1024 * 1024)).await;
    assert_eq!(bound.calls(), plain_calls, "content costs no call");
    assert_eq!(plain.len(), 2);

    let stripped: Vec<Value> = with_content
        .iter()
        .map(|result| {
            let mut result = result.clone();
            let members = result.as_object_mut().expect("a result");
            members.remove("content");
            members.remove("provenance");
            result
        })
        .collect();
    assert_eq!(stripped, plain, "the keys, revisions and labels stand");
    assert_eq!(
        with_content[0]["content"],
        json!({"category": "DECISION", "summary": large_summary(), "rationale": LARGE_RATIONALE})
    );
    assert_eq!(
        with_content[1]["content"],
        json!({"category": "DECISION", "summary": SMALL_SUMMARY, "rationale": ""})
    );
    let provenance = json!({"source_kind": "assistant", "lineage": "eidnara_memory",
        "label": "inferred", "scope": "workspace"});
    for result in &with_content {
        assert_eq!(result["provenance"], provenance, "{result}");
        let request = ReadRequest {
            request_id: "r-1".to_owned(),
            handle: handle.to_owned(),
            source: "memory".to_owned(),
            key: result["key"].as_str().expect("a key").to_owned(),
            revision: result["revision"].as_u64().expect("a revision"),
            deadline_ms: 5000,
        };
        let read: ReadAnswer = gateway.read(&request, start()).await;
        let read = serde_json::to_value(&read).unwrap();
        assert_eq!(read["outcome"], "content", "{read}");
        assert_eq!(read["content"], result["content"]);
        assert_eq!(read["provenance"], result["provenance"]);
        assert_eq!(bound.calls(), 2, "a Read is a lookup and a read");
    }
}

/// A record is attached, in rank order, while its bytes fit what is left of `content_bytes`: 41 bytes attach the
/// small record behind the large one, which does not fit; 149 and 189 attach the large record alone, since 0 and 40
/// bytes are left for the small one's 41; 190 attach both. A Find that names no source that takes content is
/// refused, and a gateway not started to attach content lists no `content` among its capabilities and refuses the
/// member with `malformed_request`. An implementation that stops at the first record that does not fit, or that
/// counts the summary alone, fails here.
#[tokio::test]
async fn a_record_is_attached_while_it_fits_and_a_gateway_of_release_1_refuses_the_member() {
    let daemon = Daemon::start().await;
    two_memories(&daemon).await;
    let started = bound(&daemon, true).await;
    let (gateway, handle) = (&started.gateway, started.handle.as_str());
    let attached = |results: &[Value]| -> Vec<bool> {
        results
            .iter()
            .map(|result| {
                let both = (result.get("content"), result.get("provenance"));
                assert_eq!(both.0.is_some(), both.1.is_some(), "{result}");
                both.0.is_some()
            })
            .collect()
    };
    for (content_bytes, expected) in [
        (1, [false, false]),
        (40, [false, false]),
        (41, [false, true]),
        (148, [false, true]),
        (149, [true, false]),
        (189, [true, false]),
        (190, [true, true]),
    ] {
        let results = results(gateway, handle, Some(content_bytes)).await;
        assert_eq!(attached(&results), expected, "{content_bytes} bytes");
    }
    assert_eq!(
        attached(&results(gateway, handle, None).await),
        [false, false]
    );
    let refusal = json!({"request_id": "f-1", "refusal": "malformed_request"});
    let elsewhere = FindRequest {
        sources: vec!["elsewhere".to_owned()],
        ..find_request(handle, Some(190))
    };
    assert_eq!(
        decoded(&find(gateway, &elsewhere).await),
        refusal,
        "no requested source takes content"
    );
    drop(started);

    let plain = bound(&daemon, false).await;
    let (gateway, handle) = (&plain.gateway, plain.handle.as_str());
    assert_eq!(
        plain.capabilities,
        json!([{"source": "memory", "operations": ["find", "read"]}])
    );
    plain.calls();
    let refused = decoded(&find(gateway, &find_request(handle, Some(190))).await);
    assert_eq!(refused, refusal);
    assert_eq!(plain.calls(), 0, "refused before any call");
    assert_eq!(results(gateway, handle, None).await.len(), 2);
}
