//! An outside seat's prototype (h85, explore, fields): the records a client holds by key and revision
//! ([`portable_contract::Held`]) against the fixture daemon. A Find's results are read back through the holder, and
//! each answer is compared with the Read the gateway answers for the same result at that moment, while the store
//! corrects one memory, marks one stale and hides one.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use portable_contract::{
    FindAnswer, FindBody, FindRequest, FindResult, Held, Label, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, SourceReport,
};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Received, Route, Rows, SeedMemory, SeedStatement,
    Unreachable, Wire, Written,
};
use serde_json::json;

use super::{ALPHA_ROOT, Daemon, bind_request, handle_of, seeded, start};

/// The query both staging memories of the test hold a term of: the port's memory holds both terms, the host's one.
const QUERY: &str = "staging port";

/// The fixture daemon's seam, counting the gateway's calls of `kernel.chain` and `kernel.read`.
struct Counting {
    wire: Wire,
    chains: Arc<AtomicUsize>,
    reads: Arc<AtomicUsize>,
}

impl Seam for Counting {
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
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.wire.read(route, rows, limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.chains.fetch_add(1, Ordering::Relaxed);
        self.wire.chain(route, ids, limit).await
    }
}

/// A gateway bound to `ws-alpha` whose clock stands at [`start`], with the counts of its daemon calls.
struct Bound {
    gateway: Gateway<Counting>,
    handle: String,
    chains: Arc<AtomicUsize>,
    reads: Arc<AtomicUsize>,
}

impl Bound {
    async fn on(daemon: &Daemon) -> Self {
        let chains = Arc::<AtomicUsize>::default();
        let reads = Arc::<AtomicUsize>::default();
        let seam = Counting {
            wire: Wire::at(&daemon.fixture.connection_file()),
            chains: Arc::clone(&chains),
            reads: Arc::clone(&reads),
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            gateway,
            handle,
            chains,
            reads,
        }
    }

    /// The calls of `kernel.chain` and of `kernel.read` since the last take.
    fn calls(&self) -> (usize, usize) {
        (
            self.chains.swap(0, Ordering::Relaxed),
            self.reads.swap(0, Ordering::Relaxed),
        )
    }

    /// The results and the source reports of a Find for [`QUERY`] at limit 10, which must be complete.
    async fn find(&self) -> (Vec<FindResult>, Vec<SourceReport>) {
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: self.handle.clone(),
            query: QUERY.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 10,
            deadline_ms: 5_000,
            candidates: None,
        };
        let received = Received {
            at: start(),
            ..Received::now()
        };
        let answer: FindAnswer = self.gateway.find(&request, received).await;
        let FindBody::Found { results, sources } = answer.body else {
            panic!("the Find is refused");
        };
        let report = serde_json::to_value(&sources).unwrap();
        assert_eq!(
            report,
            json!([{"source": "memory", "outcome": "complete", "freshness": "current"}])
        );
        (results, sources)
    }

    /// What the gateway's Read answers for `result` now.
    async fn read(&self, result: &FindResult) -> ReadOutcome {
        let request = ReadRequest {
            request_id: "r-1".to_owned(),
            handle: self.handle.clone(),
            source: result.source.clone(),
            key: result.key.clone(),
            revision: result.revision,
            deadline_ms: 5_000,
        };
        let answer: ReadAnswer = self.gateway.read(&request, start()).await;
        match answer.body {
            ReadBody::Answered(outcome) => outcome,
            ReadBody::Refused { .. } => panic!("the Read is refused"),
        }
    }

    /// `results` of a Find that reported `sources`, read back through `held`, with the calls of `kernel.chain` and
    /// `kernel.read` that took.
    async fn read_back(
        &self,
        held: &mut Held,
        results: &[FindResult],
        sources: &[SourceReport],
    ) -> (Vec<ReadOutcome>, (usize, usize)) {
        self.calls();
        let runtime = tokio::runtime::Handle::current();
        let outcomes = tokio::task::block_in_place(|| {
            held.read_back(results, sources, |result| {
                runtime.block_on(self.read(result))
            })
        });
        (outcomes, self.calls())
    }

    /// What the gateway's Read answers for each of `results` now, with no holder between.
    async fn read_each(&self, results: &[FindResult]) -> Vec<ReadOutcome> {
        let mut outcomes = Vec::new();
        for result in results {
            outcomes.push(self.read(result).await);
        }
        outcomes
    }
}

/// Seeds a memory as the memory tool writes one, in `ws-alpha`.
async fn put(daemon: &Daemon, name: &str, text: &str) -> Written {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    seeded(daemon, "ws-alpha", &statement).await
}

/// The keys and revisions of `results`, in their order.
fn pairs(results: &[FindResult]) -> Vec<(&str, u64)> {
    results
        .iter()
        .map(|result| (result.key.as_str(), result.revision))
        .collect()
}

/// The summary of a `content` outcome.
fn summary(outcome: &ReadOutcome) -> &str {
    match outcome {
        ReadOutcome::Content { content, .. } => &content.summary,
        other => panic!("no content: {other:?}"),
    }
}

/// Fails a holder that answers a held record where the store has corrected it, one that answers the label it read
/// where the store has marked the record since, one that reads a held record again, and a gateway whose Find names
/// a pair whose Read answers other content than an earlier Read of the same pair. The store's steps are a
/// correction, a mark and a rejection, each through the route the product's own writers use.
#[tokio::test(flavor = "multi_thread")]
async fn a_held_record_is_what_read_answers_until_the_store_names_another_pair() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let port = put(&daemon, "port", "the staging port is 4321").await;
    let host = put(&daemon, "host", "the staging host is stage.example").await;
    let rule = put(&daemon, "rule", "the staging rule: no deploys on Friday").await;
    let bound = Bound::on(&daemon).await;
    let mut held = Held::new(1 << 20);

    // The first read-back reads every result: one chain lookup and one read of the head for each.
    let (results, sources) = bound.find().await;
    assert_eq!(
        pairs(&results),
        [
            (port.object_id.as_str(), 1),
            (rule.object_id.as_str(), 1),
            (host.object_id.as_str(), 1)
        ]
    );
    let (first, calls) = bound.read_back(&mut held, &results, &sources).await;
    assert_eq!(calls, (3, 3));
    assert_eq!(first, bound.read_each(&results).await);
    assert_eq!(summary(&first[0]), "the staging port is 4321");

    // The same Find again: no call, and each answer is what a Read answers now.
    let (results, sources) = bound.find().await;
    let (again, calls) = bound.read_back(&mut held, &results, &sources).await;
    assert_eq!(calls, (0, 0));
    assert_eq!(again, bound.read_each(&results).await);

    // A correction gives the port's memory another revision under its key: that result alone is read.
    let correction = SeedStatement::Correct {
        predecessor: &port,
        memory: SeedMemory::tool("DECISION", "the staging port is 5555"),
        writer: "agent:test",
    };
    let corrected = seeded(&daemon, "ws-alpha", &correction).await;
    assert_eq!(corrected.revision, 2);
    let (results, sources) = bound.find().await;
    assert_eq!(
        pairs(&results),
        [
            (port.object_id.as_str(), 2),
            (rule.object_id.as_str(), 1),
            (host.object_id.as_str(), 1)
        ]
    );
    let (after, calls) = bound.read_back(&mut held, &results, &sources).await;
    assert_eq!(calls, (1, 1));
    assert_eq!(after, bound.read_each(&results).await);
    assert_eq!(summary(&after[0]), "the staging port is 5555");

    // A mark changes the host's label and no revision: the held record is answered under the result's label.
    let marked = json!({"op": "disposition", "object_id": host.object_id, "event": "mark_stale"});
    daemon.commit(alpha, "mark-host-stale", vec![marked]).await;
    let (results, sources) = bound.find().await;
    assert_eq!(results[2].label, Some(Label::Outdated));
    let (labeled, calls) = bound.read_back(&mut held, &results, &sources).await;
    assert_eq!(calls, (0, 0));
    assert_eq!(labeled, bound.read_each(&results).await);
    let ReadOutcome::Content { provenance, .. } = &labeled[2] else {
        panic!("no content");
    };
    assert_eq!(provenance.label, Some(Label::Outdated));

    // A rejection hides the rule: no Find names it, so nothing is answered for it, held or not.
    let rejected =
        json!({"op": "disposition", "object_id": rule.object_id, "event": "explicit_reject"});
    daemon.commit(alpha, "reject-rule", vec![rejected]).await;
    let (results, sources) = bound.find().await;
    assert_eq!(
        pairs(&results),
        [(port.object_id.as_str(), 2), (host.object_id.as_str(), 1)]
    );
    let (hidden, calls) = bound.read_back(&mut held, &results, &sources).await;
    assert_eq!(calls, (0, 0));
    assert_eq!(hidden, bound.read_each(&results).await);
}
