//! What a host saves that asks the contract crate's client for held content before it reads a Find's result: the
//! client over the gateway library, in process, on the fixture daemon, with the memories and the questions of the
//! repository's search fixture.

use std::collections::{HashMap, HashSet};
use std::io::BufReader;
use std::path::Path;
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
pub(super) fn fixture() -> (Vec<String>, Vec<(String, usize)>) {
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
    /// The thread the gateway serves on, which answers the request ids of the Read lines that reached it.
    gateway: JoinHandle<Vec<String>>,
    /// How many Reads were sent, and the request ids of the answers among theirs that held `content`.
    sent: usize,
    answered: Vec<String>,
    /// The calls sent again.
    resent: usize,
}

impl Host {
    async fn bound(daemon: &Daemon) -> Self {
        daemon.await_live_connections(1).await;
        let (requests, to_gateway) = std::io::pipe().expect("a pipe");
        let (from_gateway, answers) = std::io::pipe().expect("a pipe");
        let mut gateway = daemon.gateway().with_clock(start);
        let runtime = tokio::runtime::Handle::current();
        let gateway = std::thread::spawn(move || {
            let mut reads = Vec::new();
            let arrivals = Ingress::start(BufReader::new(requests)).expect("the ingress starts");
            let noted = arrivals.inspect(|arrival| {
                let line = arrival
                    .as_ref()
                    .ok()
                    .and_then(|arrival| arrival.line.as_deref());
                if let Some(Ok(Request::Read(read))) = line.map(decode_request) {
                    reads.push(read.request_id);
                }
            });
            runtime.block_on(async {
                let log = std::io::sink();
                let served = serve_arrivals(&mut gateway, noted, answers, log).await;
                assert_eq!(served.expect("the gateway answers"), Served::Ended);
                gateway.close().await;
            });
            reads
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
            gateway,
            sent: 0,
            answered: Vec::new(),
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
                from: None,
            });
            match reply {
                Reply::Answer(ReadAnswer {
                    request_id: Some(id),
                    body: ReadBody::Answered(ReadOutcome::Content { content, .. }),
                }) => {
                    self.answered.push(id);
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

    /// Ends the gateway and answers how many of the Reads that reached it gave the host content: each Read the host
    /// has content from reached it as one line, and no Read reached it that the host did not send.
    fn end(self) -> usize {
        drop(self.client);
        let at_gateway = self.gateway.join().expect("the gateway ends");
        let lines: HashSet<&String> = at_gateway.iter().collect();
        assert_eq!(lines.len(), at_gateway.len(), "a Read line came twice");
        assert!(
            at_gateway.len() <= self.sent,
            "a Read the host did not send"
        );
        let answered: HashSet<&String> = self.answered.iter().collect();
        assert_eq!(answered.len(), self.answered.len(), "an answer came twice");
        assert!(answered.is_subset(&lines), "content with no Read line");
        answered.len()
    }
}

/// Over the 24 questions of the search fixture at limit 10, a host that sends a Read for every result sends 172, and
/// one that asks the client for held content first gets the same 172 texts with one Read for each memory found, at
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
    let mut arms = Vec::new();
    for asks_held in [false, true] {
        let mut host = Host::bound(&daemon).await;
        let mut found = Vec::new();
        for (question, _) in &questions {
            for result in host.find(question) {
                let held = asks_held.then(|| host.client.held(&result)).flatten();
                let content = match held {
                    Some(held) => held.content,
                    None => host.read(&result),
                };
                assert_eq!(&content.summary, texts[&result.key]);
                found.push((question, result.key));
            }
        }
        arms.push((found, host.end()));
    }
    let [(every, reads), (beside_held, fewer_reads)] = &arms[..] else {
        panic!("two arms");
    };
    assert_eq!((every.len(), *reads), (172, 172));
    assert_eq!(beside_held, every, "the same results for each question");
    let memories: HashSet<_> = every.iter().map(|(_, key)| key).collect();
    assert_eq!(*fewer_reads, memories.len());
}
