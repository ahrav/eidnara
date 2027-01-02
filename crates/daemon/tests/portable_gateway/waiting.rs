//! What a Find and a Read tell of a message that a user typed and that is no memory yet, over the fixture daemon, whose
//! capture a test drives as a harness does.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use host_runtime::ClientRoute;
use portable_contract::Request;
use portable_gateway::{CallFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire};
use serde_json::{Value, json};

use super::find::find_request;
use super::label::{read, read_request};
use super::support::direct_host::request_json;
use super::{Daemon, Unhurried, decoded, find, handle_of, mapped, route_on, start, tools};
use crate::support::gateway_process::GatewayProcess as Process;

const MODEL: &str = "glasshouse/teallantern";

/// The rule of every test, each time with another port.
fn rule(port: usize) -> String {
    format!("Use port {port} for the staging server.")
}

/// A harness's session at one root, whose calls of capture the test makes.
struct Session<'a> {
    daemon: &'a Daemon,
    route: ClientRoute,
    id: &'static str,
    typed: AtomicUsize,
}

impl<'a> Session<'a> {
    async fn open(
        daemon: &'a Daemon,
        root: &Path,
        [harness, id]: [&'static str; 2],
        principal: Option<&str>,
    ) -> Self {
        Self {
            daemon,
            route: route_on(&daemon.client, root, [harness, id], principal).await,
            id,
            typed: AtomicUsize::new(0),
        }
    }

    async fn call(&self, method: &str, mut body: Value) -> Value {
        body["method"] = json!(method);
        body["session_id"] = json!(self.id);
        request_json(&self.daemon.client, self.route, body).await
    }

    /// Hands in a message of `role`, which waits from then on.
    async fn hand_in(&self, role: &str, text: &str) {
        let at = self.typed.fetch_add(1, Ordering::SeqCst);
        let message = json!({"id": format!("m-{at}"), "role": role, "text": text});
        let taken = self
            .call("memory.capture", json!({"messages": [message]}))
            .await;
        assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
    }

    /// Has the one waiting message read: the answer of a model that takes it whole as a rule, in the place of the stored
    /// one where there is one. The message waits until [`Session::hand_back`] has stored it.
    async fn reading(&self) -> Value {
        let work = self
            .call("memory.capture.next", json!({"model": MODEL}))
            .await;
        let prompt = work["prompt"].as_str().unwrap_or_else(|| panic!("{work}"));
        let prompt: Value = serde_json::from_str(prompt).unwrap();
        let message = &prompt["messages"][0];
        let mut memory = json!({
            "category": "CONSTRAINTS", "content": message["text"], "quote": message["text"],
            "speaker": "user",
        });
        if let Some(stored) = prompt["existing_memories"].get(0) {
            memory["replaces"] = stored["id"].clone();
        }
        let decision = json!({"message_id": message["id"], "memories": [memory]});
        let output = json!({"version": 1, "decisions": [decision]}).to_string();
        json!({"lease": work["lease"], "model": work["model"], "output": output})
    }

    async fn hand_back(&self, reading: Value) {
        let submitted = self.call("memory.capture.submit", reading).await;
        assert_eq!(submitted["state"], "processed", "{submitted}");
    }

    /// Has the user state `text`, and has it read and stored.
    async fn state(&self, text: &str) {
        self.hand_in("user", text).await;
        let reading = self.reading().await;
        self.hand_back(reading).await;
    }
}

/// A daemon whose user names a model for capture.
async fn daemon() -> Daemon {
    let chain = json!({"history_summarizer": {"model": MODEL}}).to_string();
    Daemon::start_beside(Some(&chain)).await
}

/// A checkout in the scratch directory, by its real path.
fn checkout(daemon: &Daemon, name: &str) -> PathBuf {
    let directory = daemon.scratch.path().join(name);
    std::fs::create_dir_all(directory.join(".git")).expect("a checkout");
    directory.canonicalize().expect("the checkout's real path")
}

/// `gateway` bound to the project at `directory` under `version` as `principal`, with its handle.
async fn bound<D: Seam>(
    gateway: Gateway<D>,
    directory: &Path,
    (version, principal): (u32, &str),
) -> (Gateway<D>, String) {
    let mut gateway = gateway.with_clock(start);
    let mut bind = mapped("b-1", "ws-staging", directory);
    bind.versions = vec![version];
    bind.principal = principal.to_owned();
    let handle = handle_of(&gateway.bind(&bind).await);
    (gateway, handle)
}

/// The report of `memory` and the pairs of a Find for the rule.
async fn found<D: Seam>(gateway: &Gateway<D>, handle: &str) -> (Value, Vec<(String, u64)>) {
    let answer = decoded(&find(gateway, &find_request(handle, "staging server", 8)).await);
    let results = answer["results"].as_array().expect("results").iter();
    let pair = |it: &Value| {
        let key = it["key"].as_str().expect("a key").to_owned();
        (key, it["revision"].as_u64().expect("a revision"))
    };
    (answer["sources"][0].clone(), results.map(pair).collect())
}

fn report(waiting: &str) -> Value {
    json!({
        "source": "memory", "outcome": "complete", "freshness": "current",
        "waiting": {"outcome": waiting},
    })
}

async fn read_at<D: Seam>(gateway: &Gateway<D>, handle: &str, pair: (&str, u64)) -> Value {
    decoded(&read(gateway, &read_request(handle, pair.0, pair.1)).await)
}

/// A decision is stored, and the user types its correction in another harness, whose session ends ahead of the reading.
/// Until the message is stored each Find and Read of either version says that one waits, also while a model has it and
/// behind a further session of the first harness, which gets no work. Behind the reading the old pair reads `changed`, and
/// nothing waits beside the correction. It rejects a build that says nothing, and one that takes the message for read once
/// a model has it.
#[tokio::test]
async fn a_correction_that_waits_is_told_until_it_is_stored() {
    let daemon = daemon().await;
    let directory = checkout(&daemon, "staging");
    let pi = Session::open(&daemon, &directory, ["pi", "pi-1"], None).await;
    pi.state(&rule(4321)).await;

    let mut gateways = Vec::new();
    for version in [1, 2] {
        gateways.push(bound(daemon.unhurried(), &directory, (version, "p-1")).await);
    }
    let (told, pairs) = found(&gateways[0].0, &gateways[0].1).await;
    assert_eq!(told, report("none"));
    let [(key, first)] = pairs.as_slice() else {
        panic!("one rule: {pairs:?}");
    };
    let told = async |waiting: &str| {
        for (gateway, handle) in &gateways {
            assert_eq!(
                found(gateway, handle).await,
                (report(waiting), pairs.clone())
            );
            let read = read_at(gateway, handle, (key, *first)).await;
            assert_eq!(read["outcome"], "content", "{read}");
            assert_eq!(read["waiting"], json!({"outcome": waiting}), "{read}");
        }
    };
    told("none").await;

    let opencode = Session::open(&daemon, &directory, ["opencode", "opencode-1"], None).await;
    opencode.hand_in("user", &rule(5000)).await;
    told("some").await;
    let later = Session::open(&daemon, &directory, ["pi", "pi-2"], None).await;
    let work = later
        .call("memory.capture.next", json!({"model": MODEL}))
        .await;
    assert_eq!(work.get("prompt"), None, "{work}");

    let reading = opencode.reading().await;
    told("some").await;
    opencode.hand_back(reading).await;
    for (gateway, handle) in &gateways {
        let moved = read_at(gateway, handle, (key, *first)).await;
        let changed = json!({
            "request_id": "r-1", "outcome": "changed", "key": key, "revision": first + 1,
        });
        assert_eq!(moved, changed);
        let read = read_at(gateway, handle, (key, first + 1)).await;
        assert_eq!(read["waiting"], json!({"outcome": "none"}), "{read}");
        let corrected = vec![(key.clone(), first + 1)];
        assert_eq!(found(gateway, handle).await, (report("none"), corrected));
    }
}

/// What was typed and is unread is told while the harness in which it was typed is open and once it was closed, by a
/// host's gateway and by the tool mode, which also says it in a block of its own. Behind the reading by a later session of
/// that harness neither does. It rejects a build that tells of a message only while its session is open, or only behind
/// it, and a tool mode that hands the member on in no words.
#[tokio::test]
async fn a_waiting_message_is_told_with_its_harness_open_and_closed_and_by_the_tool_mode() {
    let daemon = daemon().await;
    let directory = checkout(&daemon, "staging");
    let pi = Session::open(&daemon, &directory, ["pi", "pi-1"], None).await;
    pi.state(&rule(4321)).await;
    let (gateway, handle) = bound(daemon.unhurried(), &directory, (1, "p-1")).await;
    let (_, pairs) = found(&gateway, &handle).await;
    let [(key, first)] = pairs.as_slice() else {
        panic!("one rule: {pairs:?}");
    };
    let bind = Request::Bind(mapped("b-tools", "ws-staging", &directory));
    let launch = serde_json::to_value(bind).unwrap()["bind"].to_string();
    let told = async |moment: &str, waiting: &str, revision: u64| {
        assert_eq!(
            found(&gateway, &handle).await.0,
            report(waiting),
            "{moment}"
        );
        let content = read_at(&gateway, &handle, (key, revision)).await;
        assert_eq!(content["waiting"], json!({"outcome": waiting}), "{moment}");
        let mut server = Process::start(daemon.fixture.root(), &["--tools", &launch]);
        // The process gives its look the time that it has, so a call whose look came late is made again.
        let mut id = 0;
        let mut settled = |call: &dyn Fn(u64) -> String| loop {
            id += 1;
            let result = tools::result(&mut server, &call(id));
            let answer = &result["structuredContent"];
            let told = [&answer["sources"][0], answer].map(|it| &it["waiting"]["outcome"]);
            if id > 8 || told.iter().all(|word| **word != "unknown") {
                break result;
            }
        };
        let find = settled(&|id| tools::find_call(id, "staging server"));
        let read = settled(&|id| tools::read_call(id, &json!(key), revision));
        assert_eq!(
            find["structuredContent"]["sources"][0],
            report(waiting),
            "{moment}"
        );
        assert_eq!(
            read["structuredContent"]["waiting"], content["waiting"],
            "{moment}"
        );
        assert_eq!(
            read["structuredContent"]["content"], content["content"],
            "{moment}"
        );
        for result in [find, read] {
            let blocks = result["content"].as_array().expect("blocks").iter();
            let says = |block: &&Value| {
                let text = block["text"].as_str().unwrap_or_default();
                text.starts_with("A message that the user typed in this workspace waits to be read")
            };
            let said = blocks.filter(says).count();
            assert_eq!(said, usize::from(waiting == "some"), "{moment}: {result}");
        }
        assert_eq!(server.finish().0, 0, "{moment}");
    };
    told("nothing typed", "none", *first).await;
    let opencode = Session::open(&daemon, &directory, ["opencode", "opencode-1"], None).await;
    opencode.hand_in("user", &rule(5000)).await;
    told("open", "some", *first).await;
    (daemon.client.close_route(opencode.route).await).expect("the route closes");
    told("closed", "some", *first).await;
    let later = Session::open(&daemon, &directory, ["opencode", "opencode-2"], None).await;
    let reading = later.reading().await;
    later.hand_back(reading).await;
    told("read", "none", first + 1).await;
}

/// Each row is one waiting message in a project of its own, and the bindings of that project that are told of it: under
/// version 2 the principal that it names, or every one where it names none, and under version 1, which names none to the
/// store, where it names none. A binding of another project is told of none, and an assistant's message of none at all.
/// It rejects a build that looks into the queue of the binding's own name alone, one that looks into the whole project's,
/// one that goes by one harness and one that counts what the assistant said.
#[tokio::test]
async fn a_message_is_told_to_its_own_person_and_where_it_names_nobody() {
    let daemon = daemon().await;
    let elsewhere = checkout(&daemon, "elsewhere");
    let binds = [(1, "alice"), (2, "alice"), (2, "bob")];
    #[rustfmt::skip]
    let rows = [
        (["pi", "named"], Some("alice"), "user", ["none", "some", "none"]),
        (["opencode", "nobodys"], None, "user", ["some", "some", "some"]),
        (["cli", "hosts"], Some("bob"), "user", ["none", "none", "some"]),
        (["pi", "assistants"], None, "assistant", ["none", "none", "none"]),
    ];
    for (session, principal, role, expected) in rows {
        let directory = checkout(&daemon, session[1]);
        let opened = Session::open(&daemon, &directory, session, principal).await;
        opened.hand_in(role, &rule(4321)).await;
        for (bind, told) in binds.into_iter().zip(expected) {
            let (gateway, handle) = bound(daemon.unhurried(), &directory, bind).await;
            let (of_memory, _) = found(&gateway, &handle).await;
            assert_eq!(of_memory, report(told), "{session:?} to {bind:?}");
            let (gateway, handle) = bound(daemon.unhurried(), &elsewhere, bind).await;
            let (of_memory, _) = found(&gateway, &handle).await;
            assert_eq!(of_memory, report("none"), "{session:?} elsewhere");
        }
    }
}

/// The fixture daemon's seam, which stores the one waiting message ahead of the call that `ahead` others go before.
struct StoresBetween<'a> {
    wire: Unhurried,
    session: &'a Session<'a>,
    reading: Arc<Mutex<Option<Value>>>,
    ahead: AtomicUsize,
}

impl StoresBetween<'_> {
    async fn pass(&self) {
        if self.ahead.fetch_sub(1, Ordering::SeqCst) == 0 {
            let reading = self.reading.lock().unwrap().take();
            self.session.hand_back(reading.expect("one reading")).await;
        }
    }
}

impl Seam for StoresBetween<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(&self, on: &Route, rows: Rows<'_>, it: Duration) -> Result<Vec<u8>, CallFailed> {
        self.pass().await;
        self.wire.read(on, rows, it).await
    }

    async fn chain(&self, on: &Route, ids: &[&str], it: Duration) -> Result<Vec<u8>, CallFailed> {
        self.pass().await;
        self.wire.chain(on, ids, it).await
    }

    async fn waiting(&self, on: &Route, it: Duration) -> Result<Vec<u8>, CallFailed> {
        self.pass().await;
        self.wire.waiting(on, it).await
    }
}

/// A correction is stored ahead of each call in turn that a Find and a Read make. An answer that holds the record as it
/// stood ahead of the correction says that a message waits, and none says that no message waits beside that record. It
/// rejects a build that looks for the message behind the records: stored between the two, the correction is then told by
/// neither.
#[tokio::test]
async fn no_answer_says_none_waits_beside_a_record_that_the_message_corrected() {
    let daemon = daemon().await;
    let directory = checkout(&daemon, "staging");
    let session = Session::open(&daemon, &directory, ["pi", "pi-1"], None).await;
    session.state(&rule(4000)).await;
    let (plain, handle) = bound(daemon.unhurried(), &directory, (1, "p-1")).await;
    let (_, pairs) = found(&plain, &handle).await;
    let [(key, first)] = pairs.as_slice() else {
        panic!("one rule: {pairs:?}");
    };
    let (mut current, mut calls) = (*first, [0, 0]);
    for (operation, calls) in calls.iter_mut().enumerate() {
        loop {
            session
                .hand_in("user", &rule(current as usize + 4000))
                .await;
            let reading = Arc::new(Mutex::new(Some(session.reading().await)));
            let seam = StoresBetween {
                wire: Unhurried(Wire::at(&daemon.fixture.connection_file())),
                session: &session,
                reading: Arc::clone(&reading),
                ahead: AtomicUsize::new(*calls),
            };
            let gateway = Gateway::with_daemon(daemon.config(), seam);
            let (gateway, handle) = bound(gateway, &directory, (1, "p-1")).await;
            let (is_old, waiting) = if operation == 0 {
                let (report, pairs) = found(&gateway, &handle).await;
                (
                    pairs.contains(&(key.clone(), current)),
                    report["waiting"].clone(),
                )
            } else {
                let read = read_at(&gateway, &handle, (key, current)).await;
                (read["outcome"] == "content", read["waiting"].clone())
            };
            let at = format!("operation {operation}, stored ahead of call {calls}");
            assert!(
                !is_old || waiting == json!({"outcome": "some"}),
                "{at}: {waiting}"
            );
            current += 1;
            // Behind the last call the message still waits, and the walk is over.
            let left = reading.lock().unwrap().take();
            if let Some(reading) = left {
                session.hand_back(reading).await;
                break;
            }
            *calls += 1;
        }
    }
    // Each has the look for the message, a lookup of keys and a read of heads at the least, and a Find its page.
    assert!(calls[0] >= 4 && calls[1] >= 3, "{calls:?}");
}
