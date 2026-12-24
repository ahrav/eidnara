//! What a host saves that asks the contract crate's client for held content before it reads a Find's result: the
//! client over the gateway library, in process, on the fixture daemon, with the memories and the questions of the
//! repository's search fixture.

use std::collections::{HashMap, HashSet};
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindBody, BindReply, Client, Coverage, FindAnswer, FindBody, FindRequest,
    FindResult, Freshness, MemoryContent, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply,
    Request, decode_request,
};
use portable_gateway::{Ingress, Served, serve_arrivals};
use serde::de::DeserializeOwned;
use serde_json::json;

use super::{ALPHA_ROOT, Daemon, bind_request, insert_decision, start};

/// The memories of the search fixture and its questions, each with the index of the memory that answers it.
fn fixture() -> (Vec<String>, Vec<(String, usize)>) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/e2e-tests/tests/fixture-production-search.test.ts");
    let source = std::fs::read_to_string(path).expect("the search fixture");
    (entries(&source, "MEMORIES"), entries(&source, "QUESTIONS"))
}

/// The entries of the list `name`, which the fixture writes one to a line, each a JSON value and a comma.
fn entries<T: DeserializeOwned>(source: &str, name: &str) -> Vec<T> {
    let (_, list) = source.split_once(&format!("\nconst {name}: ")).expect(name);
    let (_, list) = list.split_once("= [\n").expect(name);
    let (list, _) = list.split_once("\n];").expect(name);
    list.lines()
        .map(|line| serde_json::from_str(line.trim().trim_end_matches(',')).expect(line))
        .collect()
}

/// A host of one binding: the contract crate's client in front of a gateway on a thread of its own.
struct Host {
    client: Client,
    handle: String,
    /// The Read lines that reached the gateway.
    at_gateway: Arc<AtomicUsize>,
    gateway: JoinHandle<()>,
    /// The Reads sent, and those among them that answered `content`.
    sent: usize,
    reads: usize,
    /// The calls sent again.
    resent: usize,
}

impl Host {
    async fn bound(daemon: &Daemon) -> Self {
        daemon.await_live_connections(1).await;
        let (requests, to_gateway) = std::io::pipe().expect("a pipe");
        let (from_gateway, answers) = std::io::pipe().expect("a pipe");
        let at_gateway = Arc::<AtomicUsize>::default();
        let mut gateway = daemon.gateway().with_clock(start);
        let (runtime, seen) = (tokio::runtime::Handle::current(), Arc::clone(&at_gateway));
        let gateway = std::thread::spawn(move || {
            let arrivals = Ingress::start(BufReader::new(requests)).expect("the ingress starts");
            let counted = arrivals.inspect(|arrival| {
                let line = arrival
                    .as_ref()
                    .ok()
                    .and_then(|arrival| arrival.line.as_deref());
                if matches!(line.map(decode_request), Some(Ok(Request::Read(_)))) {
                    seen.fetch_add(1, Ordering::SeqCst);
                }
            });
            runtime.block_on(async {
                let log = std::io::sink();
                let served = serve_arrivals(&mut gateway, counted, answers, log).await;
                assert_eq!(served.expect("the gateway answers"), Served::Ended);
                gateway.close().await;
            });
        });
        let mut client = Client::new(BufReader::new(from_gateway), to_gateway).expect("a client");
        let request = bind_request("", &[1], "ws-alpha", "p-1");
        let handle = match client.bind(request, Duration::from_secs(60)) {
            BindReply::Answer(BindAnswer {
                body: BindBody::Bound { handle, .. },
                ..
            }) => handle,
            other => panic!("{other:?} is a bound answer"),
        };
        Self {
            client,
            handle,
            at_gateway,
            gateway,
            sent: 0,
            reads: 0,
            resent: 0,
        }
    }

    /// Counts a call that is sent again: one that came back `unavailable`, by the client's own cutoff or the
    /// gateway's, or a Find whose source is not `complete` and `current`.
    fn resend(&mut self) {
        self.resent += 1;
        assert!(self.resent < 20, "too many calls are sent again");
    }

    /// The results of a Find for `query` over every memory of the workspace, at limit 10.
    fn find(&mut self, query: &str) -> Vec<FindResult> {
        let searched = Coverage::Complete {
            freshness: Freshness::Current,
        };
        loop {
            let reply = self.client.find(FindRequest {
                request_id: String::new(),
                handle: self.handle.clone(),
                query: query.to_owned(),
                sources: vec!["memory".to_owned()],
                limit: 10,
                deadline_ms: 5_000,
                candidates: None,
            });
            match reply {
                Reply::Answer(FindAnswer {
                    body: FindBody::Found { results, sources },
                    ..
                }) if sources[0].coverage == searched => return results,
                Reply::Answer(FindAnswer {
                    body: FindBody::Refused { refusal },
                    ..
                }) => panic!("the Find is refused: {refusal:?}"),
                _ => self.resend(),
            }
        }
    }

    fn read(&mut self, result: &FindResult) -> MemoryContent {
        loop {
            self.sent += 1;
            let reply = self.client.read(ReadRequest {
                request_id: String::new(),
                handle: self.handle.clone(),
                source: result.source.clone(),
                key: result.key.clone(),
                revision: result.revision,
                deadline_ms: 5_000,
            });
            match reply {
                Reply::Answer(ReadAnswer {
                    body: ReadBody::Answered(ReadOutcome::Content { content, .. }),
                    ..
                }) => {
                    self.reads += 1;
                    return content;
                }
                Reply::Unavailable
                | Reply::Answer(ReadAnswer {
                    body: ReadBody::Answered(ReadOutcome::Unavailable),
                    ..
                }) => self.resend(),
                other => panic!("{other:?} is content"),
            }
        }
    }

    /// Ends the gateway and answers the Reads that gave content. The gateway saw each of those, and no Read that the
    /// host did not send.
    fn end(self) -> usize {
        drop(self.client);
        self.gateway.join().expect("the gateway ends");
        let at_gateway = self.at_gateway.load(Ordering::SeqCst);
        assert!(
            (self.reads..=self.sent).contains(&at_gateway),
            "{at_gateway} Reads reached the gateway, {} were sent and {} gave content",
            self.sent,
            self.reads
        );
        self.reads
    }
}

/// Over the 24 questions of the search fixture at limit 10, a host that sends a Read for every result sends 235, and
/// one that asks the client for held content first gets the same 235 texts with one Read for each memory found, at
/// most the 60 the store holds. Fails a client that holds nothing, one that drops what a later Find leaves out, one
/// that answers a Read from what it holds with no line, and one that gives another record's content.
#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_asks_for_held_content_first_reads_each_memory_once() {
    let (memories, questions) = fixture();
    assert_eq!((memories.len(), questions.len()), (60, 24));
    let daemon = Daemon::start().await;
    // One commit for each memory, as the memory tool writes them, through one route.
    let root = Path::new(ALPHA_ROOT);
    let route = daemon.route(root, "opencode", "writer").await;
    let mut texts = HashMap::new();
    for (index, text) in memories.iter().enumerate() {
        let key = format!("memory-{index}");
        let memory = vec![insert_decision(&key, text, json!({}))];
        (daemon.commit_through(route, root, "writer", &key, memory)).await;
        texts.insert(key, text);
    }
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    let mut results_and_reads = Vec::new();
    let mut found = HashSet::new();
    for asks_held in [false, true] {
        let mut host = Host::bound(&daemon).await;
        let mut results = 0;
        for (question, _) in &questions {
            for result in host.find(question) {
                let held = asks_held.then(|| host.client.held(&result)).flatten();
                let content = match held {
                    Some(held) => held.content,
                    None => host.read(&result),
                };
                assert_eq!(&content.summary, texts[&result.key]);
                results += 1;
                found.insert(result.key);
            }
        }
        results_and_reads.push((results, host.end()));
    }
    assert_eq!(results_and_reads, [(235, 235), (235, found.len())]);
}
