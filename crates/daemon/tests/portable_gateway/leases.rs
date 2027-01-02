//! Capture through the contract on the daemon: the library's gateway on the fixture daemon, whose queue and store the tests
//! read from its files. A scripted stand-in plays the host's model in each test, so none shows that a host's meter, deadline
//! or cancellation ran.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{RouteTarget, TargetKind};
use portable_conformance::{Quotation, Speaker, extraction};
use portable_contract::{Author, BindRequest, LeasedWork, MAX_SAID_AT_MS, Part};
use portable_gateway::{
    Gateway, GatewayConfig, MemoryAct, MemoryOrder, Received, SeedMemory, SeedStanding,
    SeedStatement, seed_as,
};
use serde_json::{Value, json};

use super::captures::{capture_of, offer_of, offer_said, outcome_of, result_of, untimed, work};
use super::end::end_request;
use super::find::find_request;
use super::label::read_request;
use super::memory_off::{checkout, end, user_tier};
use super::process::started;
use super::reach::{reach_of, without_id};
use super::support::direct_host::request_json;
use super::support::in_process_host::Host as InProcess;
use super::support::kernel_daemon::{KernelDaemon, SESSION};
use super::support::stepped_clock::{CLOCK, ClockSteps};
use super::support::user_tier_child::run_with_user_tier;
use super::{ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, handle_of, seeded};

const KITE: &str = "delta is the word for a paper kite";
const LAMP: &str = "gamma is the word for a paper lamp";
const CAPTURE_OFF: &str = r#"{"memory": {"auto_capture": false}}"#;
const CAPTURE_ON: &str = r#"{"memory": {"auto_capture": true}}"#;

fn now_ms() -> u64 {
    Received::now().unix_ms
}

/// Writes the user's file, and waits until the build takes that change to be over: 20 ms behind its stamp, and a second more
/// where the file system keeps whole seconds alone. A stamp can lie as far behind the clock, so the write waits too: a look
/// that met a no right ahead of it would else count as the later one.
async fn users_file_says(file: &Path, config: &str) {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    std::fs::write(file, config).unwrap();
    let mut stamp = std::fs::metadata(file).unwrap();
    let margin_ms = if stamp.ctime_nsec() == 0 { 1_020 } else { 20 };
    if margin_ms > 20 {
        tokio::time::sleep(Duration::from_millis(1_020)).await;
        std::fs::write(file, config).unwrap();
        stamp = std::fs::metadata(file).unwrap();
    }
    let over_by_ms = stamp.ctime() * 1_000 + stamp.ctime_nsec() / 1_000_000 + margin_ms;
    while now_ms() <= u64::try_from(over_by_ms).unwrap() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// A time behind the call, once the clock has moved on behind it: what was said then came later than all that is over by
/// the call, and is handed in later still.
async fn said_just_now() -> u64 {
    let called_at_ms = now_ms();
    while now_ms() <= called_at_ms {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let said_at_ms = now_ms();
    while now_ms() <= said_at_ms {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    said_at_ms
}

/// A row of the capture queue: its role, its text and its last error.
type Queued = (String, String, Option<String>);

/// The memory store of the data root `root`, which holds the capture queue.
fn queue_of(root: &Path) -> rusqlite::Connection {
    let store = rusqlite::Connection::open(root.join("eidnara/context/store.db"));
    let store = store.expect("the memory store opens");
    store.busy_timeout(Duration::from_secs(10)).unwrap();
    store
}

/// Each row of the capture queue, whole, in the order in which they came.
fn rows(root: &Path) -> Vec<String> {
    let store = queue_of(root);
    let read = store.prepare("SELECT * FROM memory_capture_jobs ORDER BY rowid");
    let mut read = read.unwrap();
    let columns = read.column_count();
    let row = |row: &rusqlite::Row<'_>| {
        let cells = (0..columns).map(|at| row.get::<_, rusqlite::types::Value>(at));
        let cells: rusqlite::Result<Vec<_>> = cells.collect();
        Ok(format!("{:?}", cells?))
    };
    let rows = read.query_map([], row).unwrap();
    rows.map(Result::unwrap).collect()
}

/// The row of a part that the user typed and that waits.
fn waits(text: &str) -> Queued {
    ("user".to_owned(), text.to_owned(), None)
}

/// The row of one that is given up for `error`, whose text is gone.
fn gone(error: &str) -> Queued {
    ("user".to_owned(), String::new(), Some(error.to_owned()))
}

fn queued(root: &Path) -> Vec<Queued> {
    let store = queue_of(root);
    let sql = "SELECT role, text, last_error FROM memory_capture_jobs ORDER BY rowid";
    let mut read = store.prepare(sql).unwrap();
    let rows = read.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
    rows.unwrap().map(Result::unwrap).collect()
}

/// The counted failures of each row of the capture queue.
fn failures(root: &Path) -> Vec<u32> {
    let store = queue_of(root);
    let sql = "SELECT failures FROM memory_capture_jobs ORDER BY rowid";
    let mut read = store.prepare(sql).unwrap();
    let rows = read.query_map([], |row| row.get(0));
    rows.unwrap().map(Result::unwrap).collect()
}

/// A Bind of version 3 for the workspace, the principal and the host session that `names` holds, which lists `memory`,
/// Find, Read, `capture` and `infer`.
fn bind_of([workspace, principal, session]: [&str; 3]) -> BindRequest {
    let operations = ["find", "read", "capture", "infer"].map(str::to_owned);
    BindRequest {
        host_session: session.to_owned(),
        operations: operations.to_vec(),
        ..bind_request("b-1", &[3], workspace, principal)
    }
}

/// A binding on the library's gateway and the host that holds it.
struct Host {
    gateway: Gateway,
    handle: String,
}

impl Host {
    async fn bind(daemon: &Daemon, names: [&str; 3]) -> Self {
        Self::on(daemon.gateway(), &bind_of(names)).await
    }

    async fn on(mut gateway: Gateway, bind: &BindRequest) -> Self {
        let handle = handle_of(&gateway.bind(bind).await);
        Self { gateway, handle }
    }

    /// The answer to the `capture` of `form`, without its request id.
    async fn answer(&self, form: Value) -> Value {
        let request = capture_of(&self.handle, form);
        let answer = json!(self.gateway.capture(&request, Instant::now()).await);
        without_id(answer, "c-1")
    }

    /// The outcome of `form`, which holds nothing beside its word.
    async fn word(&self, form: Value) -> String {
        let answer = self.answer(form).await;
        let word = answer["outcome"].as_str().expect("an outcome").to_owned();
        assert_eq!(answer, json!({ "outcome": word }));
        word
    }

    async fn offer(&self, parts: &[(&str, &str, &str)]) -> String {
        self.word(offer_of(parts)).await
    }

    async fn work(&self) -> LeasedWork {
        let answer = self.answer(work()).await;
        assert_eq!(answer["outcome"], "work", "{answer}");
        serde_json::from_value(answer).expect("leased work")
    }

    /// Hands back what a model that quotes `quotes`, each as the user's words, answers to `work`.
    async fn hands_back(&self, work: &LeasedWork, quotes: &[&str]) -> String {
        let output = extraction_of(work, quotes);
        self.word(result_of(&work.work_id, &output)).await
    }

    /// The key, the revision and the summary of each result of a Find of `query`, as a Read of its pair answers it.
    async fn found(&self, query: &str) -> Vec<(String, u64, String)> {
        let request = find_request(&self.handle, query, 32);
        let found = json!(self.gateway.find(&request, Received::now()).await);
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let mut read = Vec::new();
        for result in found["results"].as_array().unwrap() {
            let key = result["key"].as_str().unwrap();
            let revision = result["revision"].as_u64().expect("a result's revision");
            let request = read_request(&self.handle, key, revision);
            let answer = json!(self.gateway.read(&request, Instant::now()).await);
            let summary = answer["content"]["summary"].as_str();
            let summary = summary.unwrap_or_else(|| panic!("no content: {answer}"));
            read.push((key.to_owned(), revision, summary.to_owned()));
        }
        read
    }

    async fn summaries(&self, query: &str) -> Vec<String> {
        let found = self.found(query).await.into_iter();
        found.map(|(_, _, summary)| summary).collect()
    }
}

/// What a model that quotes each of `quotes`, a whole part each, as the user's words answers to `work`.
fn extraction_of(work: &LeasedWork, quotes: &[&str]) -> String {
    let whole = quotes.iter().map(|text| (*text, *text));
    quoting(work, &whole.collect::<Vec<_>>())
}

/// The same of pairs: the text of the part that the model names, and the words that it quotes from it, whether or not that
/// part holds them.
fn quoting(work: &LeasedWork, quotes: &[(&str, &str)]) -> String {
    let part = |text: &str, by| Part {
        id: text.to_owned(),
        by,
        said_at_ms: Some(MAX_SAID_AT_MS),
        text: text.to_owned(),
        source: None,
    };
    let by_either =
        |(text, _): &(&str, &str)| [Author::User, Author::Assistant].map(|by| part(text, by));
    let quotation = |(text, quote): &(&str, &str)| Quotation {
        id: (*text).to_owned(),
        quote: (*quote).to_owned(),
        speaker: Speaker::User,
    };
    let offered: Vec<Part> = quotes.iter().flat_map(by_either).collect();
    let answer: Vec<Quotation> = quotes.iter().map(quotation).collect();
    extraction(work, &offered, &answer).expect("an extraction")
}

/// The text of each source that `work` is made from.
fn sources(work: &LeasedWork) -> Vec<String> {
    let prompt: Value = serde_json::from_str(&work.prompt).expect("a JSON prompt");
    let sources = prompt["messages"].as_array().expect("the sources").iter();
    let text = |source: &Value| source["text"].as_str().expect("a text").to_owned();
    sources.map(text).collect()
}

fn stated(text: &str) -> String {
    format!("User stated: {text}")
}

/// The count test: behind a hand-in, the work it needs, the result and a Find of the statement, the daemon has started no
/// model run, the review has settled none and no judging is live; so it stands behind a `capture` that is `denied` for want
/// of `infer`. The user's file names a model and the smallest block, and sixteen lasting memories do not fit it, so a queue
/// that a plugin's route finds drained starts the judging: that is the control at the end, whose run is the first that the
/// backend counts and the one that the log names as ended. The review's count has no such control: the file leaves the
/// review off, as it is by default, and the daemon's own tests hold that a `cli` route enrolls no project in it. The host
/// refuses a model run on a
/// `cli` route, so a judging that such a route began would show in the count of the log's lines alone.
#[tokio::test]
async fn a_capture_through_the_contract_starts_no_model_run_of_the_daemons() {
    let users_file = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"injection_budget_tokens": 500}}"#;
    let daemon = Daemon::start_beside(Some(users_file)).await;
    let root = Path::new(ALPHA_ROOT);
    daemon.plugin_put(root, "anchor-object").await;
    for n in 0..16 {
        let text = format!(
            "Tag release {n} from the main branch only, and name in its notes each service that has to be started again."
        );
        let command = json!({"name": "memory-seed", "anchor": "anchor-object", "object_id": format!("mem_{n:032x}"),
            "category": "PROJECT_RULES", "text": text});
        let line = json!({"id": 100 + n, "command": command}).to_string() + "\n";
        let seeded = daemon.fixture.control_raw(line.as_bytes());
        assert_eq!(seeded["ok"], true, "{seeded}");
    }
    // The model runs that the backend started, those that the review settled, and whether a judging is live.
    let runs = || {
        let control = |name| daemon.fixture.control(1, name)["result"].clone();
        let (counters, live) = (control("counters"), control("block-order-judging-live"));
        let settled = control("review-drain");
        json!([counters["started"], settled["settled"], live["live"]])
    };
    let none = json!([0, 0, false]);
    assert_eq!(runs(), none);

    let names = ["ws-alpha", "p-1", "s-1"];
    let mut lacking = bind_of(names);
    lacking.operations.retain(|word| word != "infer");
    let lacking = Host::on(daemon.gateway(), &lacking).await;
    assert_eq!(lacking.offer(&[("a-kite", "user", KITE)]).await, "denied");
    assert_eq!(lacking.word(work()).await, "denied");
    assert_eq!(runs(), none, "behind a `denied`");

    let host = Host::bind(&daemon, names).await;
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
    let leased = host.work().await;
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(host.summaries("delta").await, [stated(KITE)]);
    assert_eq!(runs(), none, "behind the capture");

    let route = daemon.route(root, "opencode", "a-plugin").await;
    let next =
        json!({"method": "memory.capture.next", "session_id": "a-plugin", "model": "test/model"});
    let drained = request_json(&daemon.client, route, next).await;
    assert_eq!(drained["state"], "ready", "{drained}");
    let deadline = Instant::now() + Duration::from_secs(20);
    while runs() != json!([1, 0, false]) {
        assert!(Instant::now() < deadline, "no judging ran: {}", runs());
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop((host, lacking));
    let written = daemon.fixture.shutdown().stderr;
    let ended = written.matches("block order judging ended").count();
    assert_eq!(ended, 1, "{written}");
    assert!(!written.contains(KITE), "{written}");
}

/// Around each `denied` the rows of the capture queue and the store's tip stand as they stood: where Bind listed no
/// `capture`, on version 1, before Bind, on a binding of an alias, where Bind listed no `infer` and where the user's file
/// turns capture off. A source of the same three names waits as the `offer` and the `work` are sent and is leased as the
/// `result` is, so a `denied` that queued, leased or settled one would show. The `work`, the `result` and the `offer` that a
/// binding is served there are the control. The same `result` is `denied` to them behind the one that was `taken`, and the
/// statement stands once.
#[tokio::test]
async fn no_denied_capture_moves_the_queue_or_the_store() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let names = ["ws-alpha", "p-1", "s-1"];
    let host = Host::bind(&daemon, names).await;
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");

    let without = |word: &str| {
        let mut bind = bind_of(names);
        bind.operations.retain(|listed| listed != word);
        bind
    };
    let mut of_1 = bind_of(names);
    of_1.versions = vec![1];
    let mut of_an_alias = bind_of(names);
    of_an_alias.sources = vec!["notes".to_owned()];
    // The first one is never bound.
    let mut hosts = vec![Host {
        gateway: daemon.gateway(),
        handle: host.handle.clone(),
    }];
    for bind in [without("capture"), of_an_alias, without("infer")] {
        hosts.push(Host::on(daemon.gateway(), &bind).await);
    }
    let of_version_1 = [Host::on(daemon.gateway(), &of_1).await];
    let denied = async |hosts: &[Host], forms: &[Value]| {
        for (case, host) in hosts.iter().enumerate() {
            for form in forms {
                let before = (rows(&root), daemon.tip().await);
                assert_eq!(host.word(form.clone()).await, "denied", "{case}, {form}");
                let behind = (rows(&root), daemon.tip().await);
                assert_eq!(behind, before, "{case}, {form}");
            }
        }
    };
    let further = offer_of(&[("a-lamp", "user", LAMP)]);
    let forms = [further.clone(), work()];
    denied(&hosts, &forms).await;
    denied(&of_version_1, &[untimed(further.clone()), work()]).await;
    let users_file = user_tier(&daemon, Path::new(""));
    std::fs::create_dir_all(users_file.parent().unwrap()).unwrap();
    std::fs::write(&users_file, CAPTURE_OFF).unwrap();
    denied(std::slice::from_ref(&host), &forms).await;
    users_file_says(&users_file, CAPTURE_ON).await;

    let waiting = rows(&root);
    let leased = host.work().await;
    assert_ne!(rows(&root), waiting);
    let output = extraction_of(&leased, &[KITE]);
    let result = [result_of(&leased.work_id, &output)];
    denied(&hosts, &result).await;
    denied(&of_version_1, &result).await;
    let tip = daemon.tip().await;
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    assert_ne!(daemon.tip().await, tip);
    denied(&hosts, &result).await;
    assert_eq!(host.summaries("delta").await, [stated(KITE)]);
    assert_eq!(host.word(further).await, "accepted");
    assert_eq!(rows(&root).len(), 2);
}

/// What the kernel's store holds of the object `id` beside its text: its source kind, its lineage and each class of its
/// latest admission.
fn admission(root: &Path, id: &str) -> Vec<String> {
    let store = rusqlite::Connection::open(root.join("eidnara/context/kernel/kernel.sqlite"));
    let sql = "SELECT o.source_kind, o.source_id, a.source_class, a.taint_class, a.maturity, a.effective_maturity, \
        a.disposition, a.visibility, a.outcome, a.sensitivity_class FROM object_registry o \
        JOIN admission_decisions a ON a.subject_object_id = o.object_id WHERE o.object_id = ?1 \
        ORDER BY a.commit_seq DESC, a.admission_decision_id DESC LIMIT 1";
    let read = |row: &rusqlite::Row<'_>| (0..10).map(|at| row.get(at)).collect();
    store.unwrap().query_row(sql, [id], read).unwrap()
}

/// The same exchange through the contract and through `memory.capture` on a plugin's route of the harness `pi`, each at a
/// workspace of its own and each answered as the same script gives it, leaves equal records: the text, the label and the
/// provenance that a Read answers, the source kind, the lineage and the classes of the admission, for the user's words and
/// for the assistant's, which the model says that the user spoke.
#[tokio::test]
async fn an_exchange_through_the_contract_leaves_the_records_of_one_on_a_plugins_route() {
    let users_file = r#"{"history_summarizer": {"model": "test/model"}}"#;
    let daemon = Daemon::start_beside(Some(users_file)).await;
    let root = daemon.fixture.root().to_owned();
    let reported = "The gateway listens on port 4321.";
    let parts = [
        ("a-kite", "user", KITE),
        ("a-report", "assistant", reported),
    ];
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    assert_eq!(host.offer(&parts).await, "accepted");
    let leased = host.work().await;
    let taken = host.hands_back(&leased, &[KITE, reported]).await;
    assert_eq!(taken, "taken");

    let mut identity = route_identity(Path::new(BETA_ROOT), "pi", "a-plugin");
    identity.principal = Some("p-1".to_owned());
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = daemon.client.open_route(target, identity).await.unwrap();
    let call = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!("a-plugin");
        request_json(&daemon.client, route, body)
    };
    let messages = parts.map(|(id, role, text)| json!({"id": id, "role": role, "text": text}));
    let taken = call("memory.capture", json!({ "messages": messages })).await;
    assert_eq!(taken["state"], "accepted", "{taken}");
    let answer = call("memory.capture.next", json!({"model": "test/model"})).await;
    assert_eq!(answer["state"], "work", "{answer}");
    assert_eq!(answer["system"], leased.system);
    let of_the_plugin = LeasedWork {
        prompt: answer["prompt"].as_str().unwrap().to_owned(),
        ..leased
    };
    let output = extraction_of(&of_the_plugin, &[KITE, reported]);
    let submission = json!({"lease": answer["lease"], "model": answer["model"], "output": output});
    let submitted = call("memory.capture.submit", submission).await;
    assert_eq!(submitted["state"], "processed", "{submitted}");

    let other = Host::bind(&daemon, ["ws-beta", "p-1", "s-1"]).await;
    let records = async |host: &Host| {
        let mut records = Vec::new();
        for query in ["delta", "4321"] {
            let found = host.found(query).await;
            let [(key, revision, _)] = &found[..] else {
                panic!("not one record of {query}: {found:?}");
            };
            let request = read_request(&host.handle, key, *revision);
            let read = host.gateway.read(&request, Instant::now()).await;
            records.push((json!(read), admission(&root, key)));
        }
        records
    };
    let through_the_contract = records(&host).await;
    assert_eq!(records(&other).await, through_the_contract);
    let summary = |at: usize| &through_the_contract[at].0["content"]["summary"];
    assert_eq!(*summary(0), stated(KITE));
    assert_eq!(*summary(1), format!("Assistant reported: {reported}"));
    // The two records differ from each other, so an equal pair is no constant of the store.
    assert_ne!(through_the_contract[0].1, through_the_contract[1].1);
}

/// A part of `tool` and one of white space alone are queued nowhere, though the `offer` that holds them is `accepted`, and
/// one that holds no other part queues nothing. The tool's words are in no row, no prompt and no memory, also where the
/// model quotes them.
#[tokio::test]
async fn a_part_of_tool_and_a_blank_one_are_accepted_and_queued_nowhere() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    let counted = "delta: 3 kites counted";
    let (tool, blank) = (("a-count", "tool", counted), ("a-blank", "user", " \n"));
    for parts in [&[tool][..], &[blank], &[tool, blank]] {
        assert_eq!(host.offer(parts).await, "accepted");
        assert_eq!(rows(&root), [""; 0]);
    }
    assert_eq!(host.word(work()).await, "idle");
    let mixed = [tool, ("a-kite", "user", KITE), blank];
    assert_eq!(host.offer(&mixed).await, "accepted");
    assert_eq!(queued(&root), [waits(KITE)]);
    let leased = host.work().await;
    assert_eq!(sources(&leased), [KITE]);
    assert!(!json!(leased).to_string().contains(counted));
    // The output gives the tool's words as the user's, under the one source there is, which does not hold them.
    let output = quoting(&leased, &[(KITE, counted)]);
    let result = result_of(&leased.work_id, &output);
    assert_eq!(host.word(result).await, "taken");
    let held = rows(&root).concat();
    assert!(!held.contains(counted), "{held}");
    assert_eq!(host.found("delta kites counted").await, []);
}

/// Copies the queue's first row `count` times, each under names of its own and in the queue that `project` names, or in the
/// row's own. The copies stand for sources that other sessions left waiting.
fn fill(root: &Path, count: u32, project: Option<&str>) {
    let sql = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1) \
        INSERT INTO memory_capture_jobs(job_id, project, harness, session_id, message_id, role, text, created_at_ms) \
        SELECT printf('%064x', i), COALESCE(?2, project), harness, 'a-filler', printf('filler-%d', i), role, \
        'a marked filler', created_at_ms FROM n, (SELECT * FROM memory_capture_jobs ORDER BY rowid LIMIT 1)";
    let filled = queue_of(root).execute(sql, rusqlite::params![count, project]);
    assert_eq!(filled.unwrap(), count as usize);
}

/// Takes one of the copies that [`fill`] made out of the queue.
fn make_room(root: &Path) {
    let sql = "DELETE FROM memory_capture_jobs WHERE message_id = 'filler-1'";
    assert_eq!(queue_of(root).execute(sql, []).unwrap(), 1);
}

/// With one place left of the 1,024 that a queue has, an `offer` of two parts is `unavailable` and hands in the first; sent
/// again once there is room it is `accepted`, and each of its parts is one source.
#[tokio::test]
async fn an_offer_that_met_a_full_queue_is_sent_again_and_queues_each_part_once() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let other = Host::bind(&daemon, ["ws-alpha", "p-1", "s-2"]).await;
    assert_eq!(
        other.offer(&[("a-first", "user", "beta")]).await,
        "accepted"
    );
    fill(&root, 1_022, None);
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    let parts = [("a-kite", "user", KITE), ("a-lamp", "user", LAMP)];
    let texts = |rows: &[Queued]| {
        let own = (rows.iter().map(|(_, text, _)| text))
            .filter(|text| [KITE, LAMP].contains(&text.as_str()));
        own.cloned().collect::<Vec<_>>()
    };
    assert_eq!(host.offer(&parts).await, "unavailable");
    let full = queued(&root);
    assert_eq!((full.len(), texts(&full)), (1_024, vec![KITE.to_owned()]));
    make_room(&root);
    assert_eq!(host.offer(&parts).await, "accepted");
    assert_eq!(texts(&queued(&root)), [KITE, LAMP]);
    assert_eq!(sources(&host.work().await), [KITE, LAMP]);
}

/// An `offer` that answered `unavailable` ahead of its binding's `reach` is sent again behind the `reached` with the
/// `source` of each part of `assistant` stated, since the same `offer` unchanged is refused there and takes nothing in.
/// It is `accepted` whether the first send took the part in, as it did the first of the two, or not, as the second, and
/// each part is one source: none is held twice, and none is refused as one that was used before.
#[tokio::test]
async fn an_offer_sent_again_behind_a_reach_states_its_sources_and_queues_each_part_once() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let other = Host::bind(&daemon, ["ws-alpha", "p-1", "s-2"]).await;
    let filler = [("a-first", "user", "beta")];
    assert_eq!(other.offer(&filler).await, "accepted");
    fill(&root, 1_022, None);
    let mut bind = bind_of(["ws-alpha", "p-1", "s-1"]);
    bind.sources.push("notes".to_owned());
    bind.operations.push("reach".to_owned());
    let mut host = Host::on(daemon.gateway(), &bind).await;
    let parts = [("a-kite", "assistant", KITE), ("a-lamp", "assistant", LAMP)];
    let own = || {
        let rows = queued(&root).into_iter();
        let own = rows.filter(|(_, text, _)| [KITE, LAMP].contains(&text.as_str()));
        own.map(|(role, text, _)| (role, text)).collect::<Vec<_>>()
    };
    let [kite, lamp] = [KITE, LAMP].map(|text| ("assistant".to_owned(), text.to_owned()));
    assert_eq!(host.offer(&parts).await, "unavailable");
    assert_eq!(own(), std::slice::from_ref(&kite));
    make_room(&root);
    let reach = reach_of(&host.handle, &[("notes", "ws-beta")]);
    let reached = json!(host.gateway.reach(&reach).await);
    assert_eq!(reached["outcome"], "reached", "{reached}");
    let refused = json!({"refusal": "unsupported_use"});
    assert_eq!(host.answer(offer_of(&parts)).await, refused);
    assert_eq!(own(), std::slice::from_ref(&kite));
    let mut stated = offer_of(&parts);
    for part in stated["offer"]["parts"].as_array_mut().unwrap() {
        part["source"] = json!("memory");
    }
    assert_eq!(host.word(stated).await, "accepted");
    assert_eq!(own(), [kite, lamp]);
    assert_eq!(sources(&host.work().await), [KITE, LAMP]);
}

/// The document that the contract's page shows as an `output`, whole.
fn shown_output() -> Value {
    let page = include_str!("../../../../docs/portable-contract.md");
    let (_, section) = (page.split_once("### The document of an `output`\n")).expect("the section");
    let (_, shown) = section.split_once("```text\n").expect("the example");
    let (shown, _) = shown.split_once("```").expect("the example's end");
    serde_json::from_str(shown).expect("a JSON document")
}

/// The output that the contract's page shows, and each member of it as the page's table says that it may not be: what is
/// handed back is `taken`, the quotations that were used are stored as the words of their speaker and no more is, and the
/// log of `eidnara-host gateway` names the rule by which the rest was not used, or none where nothing was left out. The line
/// of the `result` is held whole, so it holds no byte of an output. The case file of the suite hands back the same document.
/// Rejects a log that says `taken` alone, a build that stores the model's own words, and a page whose example is not the
/// build's.
#[tokio::test]
async fn the_log_of_a_result_names_the_rule_by_which_its_output_was_not_used() {
    let whole = shown_output();
    let case =
        include_str!("../../../portable-conformance/fixtures-version-3/capture-whole-output.json");
    let case: Value = serde_json::from_str(case).expect("a case");
    assert_eq!(
        case["steps"][4]["capture"]["form"]["result"]["output"],
        whole
    );
    // The output with this member of the object at the place, or without it where the value is null.
    let with = |place: &str, member: &str, value: Value| {
        let mut output = whole.clone();
        let object = output.pointer_mut(place).and_then(Value::as_object_mut);
        let object = object.expect("an object");
        object.remove(member);
        object.extend((!value.is_null()).then(|| (member.to_owned(), value)));
        output.to_string()
    };
    let all = |member: &str, value: Value| with("", member, value);
    let first = |member: &str, value: Value| with("/decisions/0", member, value);
    let memory = |member: &str, value: Value| with("/decisions/0/memories/0", member, value);
    let (one, two) = (&whole["decisions"][0], &whole["decisions"][1]);
    let decided = |decisions: &[&Value]| all("decisions", json!(decisions));
    let said = one["memories"][0].clone();
    let [mut stranger, mut wrong] = [one.clone(), one.clone()];
    wrong["memories"][0]["category"] = json!("DECISION");
    let mut many = vec![said.clone(); 64];
    for (number, memory) in many.iter_mut().enumerate() {
        memory["content"] = json!(number.to_string());
    }
    stranger["message_id"] = json!("source_9");
    stranger["memories"] = json!(many);
    let (long, lower) = (
        "f".repeat(2_049),
        said["quote"].as_str().unwrap().to_lowercase(),
    );
    let quote = |of: &Value| of["memories"][0]["quote"].as_str().unwrap().to_owned();
    let (asked, reported) = (quote(one), quote(two));
    let (own, unnamed) = (stated(&asked), format!("Relayed text: {asked}"));
    let other = format!("Assistant reported: {reported}");
    let [both, relayed] = [[&*own, &*other], [&*unnamed, &*other]];
    let [second, none] = [["", &*other], ["", ""]];
    let cases = [
        (whole.to_string(), "", both),
        (format!("```json\n{whole}\n```"), "", both),
        (decided(&[two, one]), "", both),
        (decided(&[one, two, &stranger]), "", both),
        (memory("speaker", json!(null)), "", relayed),
        (memory("lifetime", json!(null)), "", both),
        (memory("replaces", json!("no-such-memory")), "", both),
        (first("memories", json!([])), "", second),
        (first("message_id", json!("t-1")), "unknown_source", none),
        (decided(&[one, one]), "unknown_source", none),
        (decided(&[two]), "source_missing", second),
        (decided(&[one, one, two]), "bounds", none),
        (first("memories", json!(many)), "bounds", none),
        (memory("category", json!("DECISION")), "category", second),
        (decided(&[&wrong]), "category", none),
        (memory("content", json!(" ")), "content", second),
        (memory("content", json!(long)), "content", second),
        (first("memories", json!([said, said])), "content", second),
        (memory("quote", json!(" ")), "quotation", second),
        (memory("quote", json!(lower)), "quotation", second),
        (first("memories", json!(null)), "schema", second),
        (memory("category", json!(null)), "schema", second),
        (memory("speaker", json!("model")), "schema", second),
        (memory("lifetime", json!("forever")), "schema", second),
        (memory("unknown", json!(1)), "schema", second),
        (first("message_id", json!(null)), "schema", none),
        (all("version", json!(null)), "schema", none),
        (all("version", json!(2)), "schema", none),
        (all("unknown", json!(1)), "schema", none),
        (format!("Here it is: {whole}"), "schema", none),
    ];
    let daemon = Daemon::start().await;
    for (at, (output, rule, stored)) in cases.into_iter().enumerate() {
        let mut process = started(&daemon, &[]).await;
        let workspace = format!("ws-{at}");
        let bound = process.exchange(&json!({"bind": bind_of([&workspace, "p-1", "s-1"])}));
        let handle = bound["handle"].as_str().expect("a handle").to_owned();
        let mut capture =
            |form: Value| process.exchange(&json!({"capture": capture_of(&handle, form)}));
        let parts = [("t-1", "user", &*asked), ("t-2", "assistant", &*reported)];
        assert_eq!(capture(offer_of(&parts))["outcome"], "accepted");
        let leased = capture(work());
        let work_id = leased["work_id"].as_str().expect("a lease");
        let taken = capture(result_of(work_id, &output));
        assert_eq!(
            taken,
            json!({"request_id": "c-1", "outcome": "taken"}),
            "{output}"
        );
        let found = ["harbor", "lantern"].map(|word| {
            let found = process.exchange(&json!({"find": find_request(&handle, word, 8)}));
            let texts = found["results"]
                .as_array()
                .expect("results")
                .iter()
                .map(|of| {
                    let (key, revision) = (of["key"].as_str().unwrap(), of["revision"].as_u64());
                    let read = read_request(&handle, key, revision.unwrap());
                    let read = process.exchange(&json!({ "read": read }));
                    read["content"]["summary"].as_str().unwrap().to_owned()
                });
            texts.collect::<Vec<_>>().join("\n")
        });
        assert_eq!(found, stored, "{output}");
        let (status, _, log) = process.finish();
        assert_eq!(status, 0, "{log}");
        let mut notes = log
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("JSON"));
        let mut note = notes
            .find(|note| note["outcome"] == "taken")
            .expect("the result's line");
        for time in ["duration_us", "wait_us"] {
            assert!(note[time].take().is_u64(), "{log}");
        }
        let mut logged = json!({"event": "answered", "request_id": "c-1", "outcome": "taken", "duration_us": null, "wait_us": null});
        if !rule.is_empty() {
            logged["unused"] = json!(rule);
        }
        assert_eq!(note, logged, "{output}");
    }
}

/// A host names its part in the place of the `prompt`'s message three times, and the part rests. Handed in again it is
/// `accepted` and makes no work; the same text under another `id` is worked at once; and a start of the daemon ends the
/// rest of the first. The shorter wait between two leases of a part is ended by the test's own step, so the rest alone is
/// seen. Rejects a build on which one of the two roads that the contract's page names is none.
#[tokio::test]
async fn another_id_for_the_text_and_a_start_of_the_daemon_end_the_rest_of_a_part() {
    let mut daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let names = ["ws-alpha", "p-1", "s-1"];
    let host = Host::bind(&daemon, names).await;
    let (first, again) = ([("t-1", "user", KITE)], [("t-1-again", "user", KITE)]);
    assert_eq!(host.offer(&first).await, "accepted");
    let end_waits = || {
        let due = "UPDATE memory_capture_jobs SET retry_at_ms = 0";
        queue_of(&root).execute(due, []).unwrap();
    };
    for _ in 0..3 {
        end_waits();
        let leased = host.work().await;
        let output = extraction_of(&leased, &[KITE]).replace("source_1", "t-1");
        let taken = host.word(result_of(&leased.work_id, &output)).await;
        assert_eq!(taken, "taken");
    }
    end_waits();
    assert_eq!(failures(&root), [3]);
    assert_eq!(host.offer(&first).await, "accepted");
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(host.offer(&again).await, "accepted");
    let leased = host.work().await;
    assert_eq!(sources(&leased), [KITE]);
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(host.summaries("delta").await, [stated(KITE)]);
    assert_eq!(host.word(work()).await, "idle");
    daemon.fixture.kill();
    host.gateway.close().await;
    let daemon = Daemon::start_over(daemon._state).await;
    let host = Host::bind(&daemon, names).await;
    assert_eq!(sources(&host.work().await), [KITE]);
}

/// With 8,192 sources waiting under other projects, an `offer` answers `unavailable` and nothing beside the word, and so
/// tells nothing of them; `idle` is all that a `work` says. Once there is room the same `offer` is `accepted`.
#[tokio::test]
async fn a_queue_that_other_projects_filled_answers_unavailable_and_tells_nothing_of_them() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let other = Host::bind(&daemon, ["ws-beta", "p-1", "s-1"]).await;
    assert_eq!(
        other.offer(&[("a-first", "user", "beta")]).await,
        "accepted"
    );
    fill(&root, 8_191, Some("another-project"));
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    let kite = [("a-kite", "user", KITE)];
    let before = rows(&root);
    assert_eq!(host.offer(&kite).await, "unavailable");
    assert_eq!(host.word(work()).await, "idle");
    assert!(rows(&root) == before);
    make_room(&root);
    assert_eq!(host.offer(&kite).await, "accepted");
    let leased = host.work().await;
    assert_eq!(sources(&leased), [KITE]);
    assert!(!json!(leased).to_string().contains("a marked filler"));
}

/// A statement stands behind its gateway's end, for a new binding, and behind the daemon's end, which a `work` meets as
/// `unavailable` and marks the gateway lost for. The part handed in again
/// there, under the same workspace, principal and host session, is `accepted` and makes no second row and no work, so a Find
/// answers the one statement. A part of another text under the same id is another part.
#[tokio::test]
async fn a_part_handed_in_again_behind_a_restart_makes_no_second_row_and_no_second_statement() {
    let mut daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let names = ["ws-alpha", "p-1", "s-1"];
    let kite = [("a-kite", "user", KITE)];
    let host = Host::bind(&daemon, names).await;
    assert_eq!(host.offer(&kite).await, "accepted");
    let leased = host.work().await;
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    end(&daemon, host.gateway).await;
    let host = Host::bind(&daemon, names).await;
    let statement = host.found("delta").await;
    let [(_, _, summary)] = &statement[..] else {
        panic!("not one statement: {statement:?}");
    };
    assert_eq!(*summary, stated(KITE));
    let before = rows(&root);
    daemon.fixture.kill();
    assert_eq!(host.word(work()).await, "unavailable");
    assert!(host.gateway.lost());
    host.gateway.close().await;

    let daemon = Daemon::start_over(daemon._state).await;
    let host = Host::bind(&daemon, names).await;
    assert_eq!(host.offer(&kite).await, "accepted");
    assert_eq!(rows(&root), before);
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(host.found("delta").await, statement);
    // The lease ended with its result, so the same one again is of no lease that stands.
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "expired");
    assert_eq!(host.offer(&[("a-kite", "user", LAMP)]).await, "accepted");
    assert_eq!(sources(&host.work().await), [LAMP]);
}

/// The user turns capture off while a lease stands. A `work` then answers `idle`, since the daemon finds the queue leased
/// ahead of its look at the user's file. The `result` is `denied` each time it is sent and stores nothing, and the lease
/// stands as it stood: once capture is on again the same `result` is `taken`, and its statement is found once. An outcome
/// that is so denied leaves the lease too. A binding that was made under the no stays without capture, and its `result`
/// under the lease of another binding of the same names ends nothing. Rejects a build that ends a lease with a `result`
/// that it refuses, which answers `expired` to the second one.
#[tokio::test]
async fn a_result_behind_the_users_no_stores_nothing_and_leaves_its_lease() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
    let leased = host.work().await;
    let (tip, before) = (daemon.tip().await, rows(&root));
    let users_file = user_tier(&daemon, Path::new(""));
    std::fs::create_dir_all(users_file.parent().unwrap()).unwrap();
    std::fs::write(&users_file, CAPTURE_OFF).unwrap();
    assert_eq!(host.word(work()).await, "idle");
    for _ in 0..2 {
        assert_eq!(host.hands_back(&leased, &[KITE]).await, "denied");
    }
    let refused = outcome_of(&leased.work_id, "refused");
    assert_eq!(host.word(refused).await, "denied");
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!((daemon.tip().await, rows(&root)), (tip, before));
    assert_eq!(host.found("delta").await, []);
    let bound_under_the_no = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    users_file_says(&users_file, CAPTURE_ON).await;
    let denied = bound_under_the_no.hands_back(&leased, &[KITE]).await;
    assert_eq!(denied, "denied");
    let lamp = [("a-lamp", "user", LAMP)];
    assert_eq!(bound_under_the_no.offer(&lamp).await, "denied");
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(host.summaries("delta").await, [stated(KITE)]);
    assert_eq!(host.offer(&lamp).await, "accepted");
    assert_eq!(sources(&host.work().await), [LAMP]);
}

/// Sends the order `act` of an operator for the workspace of [`ALPHA_ROOT`], which the daemon carries out.
async fn order(daemon: &Daemon, act: MemoryAct) {
    let order = MemoryOrder {
        act,
        workspace: "ws-alpha".to_owned(),
        directory: None,
        operator: "operator-1".to_owned(),
    };
    let (_, done) = order.send(&daemon.config()).await.expect("the order");
    assert!(done, "{act:?}");
}

/// An operator archives the workspace while a lease stands. Each form of a `capture` is then `denied`, to the binding made
/// ahead of the archive, to one made under it and to one that has reached another workspace, which is not archived, and none
/// moves the queue or the store: an `offer` queues no part, a `work`
/// leases none and the `result` of the lease stores nothing. The tip is read through another workspace's route. Behind the
/// restore the same `result` is `taken`, since such a `denied` left its lease standing, its statement is found once, and
/// the binding made under the archive hands a part in: these are the control. Rejects a build whose capture goes by the
/// memory switch as the route read it at its open: its first `offer` under an archive is `accepted`. Rejects too a gateway
/// that sends a `capture` to the workspace that a `reach` mapped.
#[tokio::test]
async fn a_capture_of_an_archived_workspace_is_denied_and_moves_nothing() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let names = ["ws-alpha", "p-1", "s-1"];
    let host = Host::bind(&daemon, names).await;
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
    let leased = host.work().await;
    order(&daemon, MemoryAct::Archive).await;
    let under_the_archive = Host::bind(&daemon, names).await;
    let mut bind = bind_of(names);
    bind.sources.push("notes".to_owned());
    bind.operations.push("reach".to_owned());
    let mut reaching = Host::on(daemon.gateway(), &bind).await;
    let reach = reach_of(&reaching.handle, &[("notes", "ws-beta")]);
    let reached = json!(reaching.gateway.reach(&reach).await);
    assert_eq!(reached["outcome"], "reached", "{reached}");
    let moved = async || {
        let read = daemon.read(Path::new(BETA_ROOT), Some(&["no-such-object"]));
        (rows(&root), read.await["tip"].clone())
    };
    let lamp = offer_of(&[("a-lamp", "user", LAMP)]);
    let result = result_of(&leased.work_id, &extraction_of(&leased, &[KITE]));
    let hosts = [&host, &under_the_archive, &reaching];
    for (case, host) in hosts.into_iter().enumerate() {
        for form in [&lamp, &work(), &result] {
            let before = moved().await;
            assert_eq!(host.word(form.clone()).await, "denied", "{case}, {form}");
            assert_eq!(moved().await, before, "{case}, {form}");
        }
    }
    order(&daemon, MemoryAct::Restore).await;
    assert_eq!(host.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(host.summaries("delta").await, [stated(KITE)]);
    assert_eq!(under_the_archive.word(lamp).await, "accepted");
    assert_eq!(queued(&root).last(), Some(&waits(LAMP)));
}

/// A binding is made while its workspace is archived and the user's file turns capture off. The user turns capture on,
/// then the operator restores the workspace, and the binding's `offer` is `denied` and queues nothing: a restore puts
/// back what the binding read at Bind, which was a no. The same `offer` of a binding made behind both is `accepted`, and
/// its part waits: that is the control.
#[tokio::test]
async fn a_restore_gives_no_capture_to_a_binding_whose_bind_read_the_users_no() {
    let daemon = Daemon::start_beside(Some(CAPTURE_OFF)).await;
    let root = daemon.fixture.root().to_owned();
    let names = ["ws-alpha", "p-1", "s-1"];
    order(&daemon, MemoryAct::Archive).await;
    let bound_under_both = Host::bind(&daemon, names).await;
    users_file_says(&user_tier(&daemon, Path::new("")), CAPTURE_ON).await;
    order(&daemon, MemoryAct::Restore).await;
    let kite = [("a-kite", "user", KITE)];
    assert_eq!(bound_under_both.offer(&kite).await, "denied");
    assert_eq!(rows(&root), [""; 0]);
    let fresh = Host::bind(&daemon, names).await;
    assert_eq!(fresh.offer(&kite).await, "accepted");
    assert_eq!(queued(&root), [waits(KITE)]);
}

/// A binding is made with capture on, and the user turns capture off while the workspace is archived. Behind the restore
/// the binding's `offer` is `denied` and queues nothing, since a restore lifts the archive's refusal and not the user's.
/// Once the file says yes the same `offer` of the same binding is `accepted`, and its part waits: that is the control.
#[tokio::test]
async fn a_restore_leaves_the_users_no_that_came_under_the_archive_standing() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    order(&daemon, MemoryAct::Archive).await;
    let users_file = user_tier(&daemon, Path::new(""));
    std::fs::create_dir_all(users_file.parent().unwrap()).unwrap();
    std::fs::write(&users_file, CAPTURE_OFF).unwrap();
    order(&daemon, MemoryAct::Restore).await;
    let kite = [("a-kite", "user", KITE)];
    assert_eq!(host.offer(&kite).await, "denied");
    assert_eq!(rows(&root), [""; 0]);
    users_file_says(&users_file, CAPTURE_ON).await;
    let kite = (kite[0], said_just_now().await);
    assert_eq!(host.word(offer_said(&[kite])).await, "accepted");
    assert_eq!(queued(&root), [waits(KITE)]);
}

/// A binding is made ahead of an archive, on a daemon that runs with no user's file. An `offer` of a part that was said while
/// the workspace was archived is `denied` behind the restore, and the queue's rows stand as they stood: no file shows a
/// change and capture was never off, so the restore's time alone refuses it. One of the same part said behind the restore is
/// `accepted`, and it waits once. Rejects a build that holds a part to the user's file and to the time capture came on again
/// alone.
#[tokio::test]
async fn an_offer_of_a_part_said_under_an_archive_is_denied_behind_the_restore() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    order(&daemon, MemoryAct::Archive).await;
    let under_the_archive = said_just_now().await;
    order(&daemon, MemoryAct::Restore).await;
    let kite = ("a-kite", "user", KITE);
    let before = rows(&root);
    let early = offer_said(&[(kite, under_the_archive)]);
    assert_eq!(host.word(early).await, "denied");
    assert_eq!(rows(&root), before);
    let behind_it = [(kite, said_just_now().await)];
    assert_eq!(host.word(offer_said(&behind_it)).await, "accepted");
    assert_eq!(queued(&root), [waits(KITE)]);
}

/// A part that was said no later than the last change of the user's file is not read later, whatever changed: one of an
/// hour ago, one said ahead of a change of another key, and one said while the file turned capture off. So is one that was
/// said under the no where the file is taken away behind it, which shows no change: the time at which capture came on again
/// alone refuses it. The `offer` that holds such a part is `denied` each time and none of its parts is queued, be the part
/// ahead of those said behind the change or behind them; the part of a tool counts for nothing. An `offer` of parts that
/// the user typed just behind the change, as the clock has it, and that come later is `accepted`, and each part that the
/// build keeps waits, as does one that came ahead of all refusals: these are the control. Rejects a build that leaves the
/// early part out behind an `accepted`, one that looks at the first part or at the last alone, one that queues the others of
/// a `denied` one or takes back what waits, one that goes by the time at which the part was handed in, and one that wants a
/// part to be said behind that.
#[tokio::test]
async fn an_offer_with_a_part_said_ahead_of_the_files_last_change_is_denied_whole() {
    let daemon = Daemon::start_beside(Some(CAPTURE_ON)).await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    let users_file = user_tier(&daemon, Path::new(""));
    let (kite, lamp) = (("a-kite", "user", KITE), ("a-lamp", "assistant", LAMP));
    let harbor = ("a-harbor", "user", "epsilon is the word for a paper harbor");
    let count = ("a-count", "tool", "delta: 3 kites counted");
    users_file_says(&users_file, CAPTURE_ON).await;
    let first = [(harbor, said_just_now().await)];
    assert_eq!(host.word(offer_said(&first)).await, "accepted");
    let waiting = rows(&root);
    assert_eq!(waiting.len(), 1);
    let denied = async |said_at_ms: u64| {
        let (early, later) = ((kite, said_at_ms), (lamp, MAX_SAID_AT_MS));
        for parts in [&[early][..], &[later, early], &[early, later]] {
            for _ in 0..2 {
                assert_eq!(host.word(offer_said(parts)).await, "denied", "{parts:?}");
            }
        }
        assert_eq!(rows(&root), waiting);
    };
    denied(now_ms() - 3_600_000).await;
    let another_key = r#"{"memory": {"auto_capture": true, "injection_budget_tokens": 500}}"#;
    let ahead = now_ms();
    users_file_says(&users_file, another_key).await;
    denied(ahead).await;
    std::fs::write(&users_file, CAPTURE_OFF).unwrap();
    let under_the_no = now_ms();
    denied(MAX_SAID_AT_MS).await;
    users_file_says(&users_file, CAPTURE_ON).await;
    denied(under_the_no).await;
    std::fs::write(&users_file, CAPTURE_OFF).unwrap();
    denied(MAX_SAID_AT_MS).await;
    let under_the_no = now_ms();
    std::fs::remove_file(&users_file).unwrap();
    denied(under_the_no).await;

    let behind = said_just_now().await;
    let parts = [(kite, behind), (count, 0), (lamp, behind)];
    assert_eq!(host.word(offer_said(&parts)).await, "accepted");
    let by_the_assistant = ("assistant".to_owned(), LAMP.to_owned(), None);
    let all = [waits(harbor.2), waits(KITE), by_the_assistant];
    assert_eq!(queued(&root), all);
}

/// The user's file lists a transient tool, whose results and the model's answer to them are kept nowhere, or holds a list
/// that cannot be read. It did so at Bind, whatever it says since, or does so since. Nothing shows the build which answers
/// of a host's model those are, so an `offer` with a part of `assistant` is refused with `unsupported_use`, and no part of
/// it is queued. The other parts are `accepted` in an `offer` without it, also beside a part of `assistant` that holds white
/// space alone, and wait: that is the control, and so is the binding that is made once the list is gone. Rejects a build
/// that answers `accepted` and drops the part, or holds it until the gateway ends, one that queues it, one that looks at the
/// first part or at the last alone, one that takes an unread list for an empty one, and one that goes by Bind's list or by
/// the present one alone.
#[tokio::test]
async fn an_answer_of_the_model_is_refused_where_the_user_lists_a_transient_tool() {
    let listed = r#"{"retention": {"transient_tools": ["vault"]}}"#;
    let unread = r#"{"retention": {"transient_tools": "vault"}}"#;
    let names = ["ws-alpha", "p-1", "s-1"];
    let (kite, lamp) = (("a-kite", "user", KITE), ("a-lamp", "assistant", LAMP));
    for (at_bind, since) in [
        (listed, None),
        (unread, None),
        (CAPTURE_ON, Some(listed)),
        (CAPTURE_ON, Some(unread)),
        (listed, Some(CAPTURE_ON)),
    ] {
        let case = format!("{at_bind}, {since:?}");
        let daemon = Daemon::start_beside(Some(at_bind)).await;
        let root = daemon.fixture.root().to_owned();
        let host = Host::bind(&daemon, names).await;
        let users_file = user_tier(&daemon, Path::new(""));
        users_file_says(&users_file, since.unwrap_or(at_bind)).await;
        for parts in [&[lamp][..], &[kite, lamp], &[lamp, kite]] {
            let answer = host.answer(offer_of(parts)).await;
            let refused = json!({"refusal": "unsupported_use"});
            assert_eq!(answer, refused, "{case}: {parts:?}");
            assert_eq!(rows(&root), [""; 0], "{case}: {parts:?}");
        }
        let blank = ("a-blank", "assistant", " \n");
        assert_eq!(host.offer(&[blank, kite]).await, "accepted", "{case}");
        assert_eq!(queued(&root), [waits(KITE)], "{case}");
        if since == Some(CAPTURE_ON) {
            let later = Host::bind(&daemon, names).await;
            assert_eq!(later.offer(&[lamp]).await, "accepted", "{case}");
        }
    }
}

/// A key that the build does not know may be a misspelled no, so it denies an `offer`. The same binding is served once the
/// user corrects the key.
#[tokio::test]
async fn a_misspelled_no_denies_each_offer_until_its_key_is_corrected() {
    let misspelled = r#"{"memory": {"auto_captur": false}}"#;
    let daemon = Daemon::start_beside(Some(misspelled)).await;
    let root = daemon.fixture.root().to_owned();
    let host = Host::bind(&daemon, ["ws-alpha", "p-1", "s-1"]).await;
    let kite = [("a-kite", "user", KITE)];
    assert_eq!(host.offer(&kite).await, "denied");
    assert_eq!(rows(&root), [""; 0]);
    users_file_says(&user_tier(&daemon, Path::new("")), CAPTURE_ON).await;
    assert_eq!(host.offer(&kite).await, "accepted");
    assert_eq!(sources(&host.work().await), [KITE]);
}

/// A binding of the same workspace, principal and host session as the one that took a lease hands its result back under the
/// lease's `work_id`, and it is `taken`: while the first binding stands, and behind its end. One of another host session or
/// of another principal is answered `expired`, and the lease stands on.
#[tokio::test]
async fn another_binding_of_the_same_names_hands_back_the_result_of_a_standing_lease() {
    let daemon = Daemon::start().await;
    let names = ["ws-alpha", "p-1", "s-1"];
    let strangers = [
        Host::bind(&daemon, ["ws-alpha", "p-1", "s-2"]).await,
        Host::bind(&daemon, ["ws-alpha", "p-2", "s-1"]).await,
    ];
    // Each binding stands to the end of the test but the one whose end is counted.
    let mut kept = Vec::new();
    for (ends, text, query) in [(false, KITE, "delta"), (true, LAMP, "gamma")] {
        let first = Host::bind(&daemon, names).await;
        assert_eq!(first.offer(&[("a-part", "user", text)]).await, "accepted");
        let leased = first.work().await;
        assert_eq!(leased.lease_ms, 180_000);
        for stranger in &strangers {
            assert_eq!(stranger.hands_back(&leased, &[text]).await, "expired");
        }
        let first = if ends {
            end(&daemon, first.gateway).await;
            None
        } else {
            Some(first)
        };
        let second = Host::bind(&daemon, names).await;
        assert_eq!(second.hands_back(&leased, &[text]).await, "taken", "{ends}");
        assert_eq!(second.summaries(query).await, [stated(text)]);
        if let Some(first) = first {
            assert_eq!(first.hands_back(&leased, &[text]).await, "expired");
            kept.push(first);
        }
        kept.push(second);
    }
}

/// An `end` takes back nothing that was handed in or leased ahead of it. A part of `user` that waits at the `end` of the
/// binding's one alias is the next piece of that binding, and the lease of that piece, which stands at the `end` of the
/// whole binding, is settled by a `result` on a new binding of the same names. That binding has reached nothing, and
/// takes a part of `assistant` that names no source.
#[tokio::test]
async fn an_end_takes_back_no_waiting_part_and_no_standing_lease() {
    let daemon = Daemon::start().await;
    let names = ["ws-alpha", "p-1", "s-1"];
    let mut bind = bind_of(names);
    bind.sources.push("notes".to_owned());
    bind.operations.extend(["reach", "end"].map(str::to_owned));
    let mut host = Host::on(daemon.gateway(), &bind).await;
    let reach = reach_of(&host.handle, &[("notes", "ws-beta")]);
    let reached = json!(host.gateway.reach(&reach).await);
    assert_eq!(reached["outcome"], "reached", "{reached}");
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
    let ended = host.gateway.end(&end_request(&host.handle, Some("notes")));
    assert_eq!(json!(ended)["outcome"], "ended");
    // As the serving loop does ahead of its next line, so the part outlives the close of the alias's route.
    host.gateway.close_ended().await;
    let leased = host.work().await;
    assert_eq!(sources(&leased), [KITE]);
    let gone = daemon.ended_connections().await;
    let ended = host.gateway.end(&end_request(&host.handle, None));
    assert_eq!(json!(ended)["outcome"], "ended");
    host.gateway.close_ended().await;
    // The lease outlives the first binding's connection, which the daemon has given up by now.
    daemon.await_ended_connections(gone + 1).await;
    let second = Host::bind(&daemon, names).await;
    assert_eq!(second.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(second.summaries("delta").await, [stated(KITE)]);
    // The first binding's `reach` marks that binding alone: one of the same names that has reached nothing takes the part.
    let unnamed = [("a-lamp", "assistant", LAMP)];
    assert_eq!(second.offer(&unnamed).await, "accepted");
}

/// A part that waits is worked by a binding of the same `workspace` id mapped alike, with its principal and host session,
/// and by no other. A binding of the same id whose Bind maps an existing project, where the first mapped none, is given
/// `idle`; so is one of another id that maps the first one's project, though the two have one workspace identity, since
/// the session that the gateway binds is of the id. The control of each is a new binding as the first was.
#[tokio::test]
async fn a_waiting_part_is_worked_under_its_workspace_id_mapped_alike_alone() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "project");
    let bind = |id: &str, session: &str, is_mapped: bool| {
        let mut bind = bind_of([id, "p-1", session]);
        bind.directory = is_mapped.then(|| project.to_str().unwrap().to_owned());
        bind.existing_project = is_mapped;
        bind
    };
    for (session, first, other) in [
        ("s-1", ("ws-alpha", false), ("ws-alpha", true)),
        ("s-2", ("ws-one", true), ("ws-two", true)),
    ] {
        let first = bind(first.0, session, first.1);
        let host = Host::on(daemon.gateway(), &first).await;
        assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
        let other = Host::on(daemon.gateway(), &bind(other.0, session, other.1)).await;
        assert_eq!(other.word(work()).await, "idle", "{session}");
        let alike = Host::on(daemon.gateway(), &first).await;
        assert_eq!(sources(&alike.work().await), [KITE], "{session}");
    }
}

/// The work of a binding shows the stored memories of its own workspace and holds no mark of what the binding may not read or
/// did not hand in: a retired memory, a rejected one, a note of another principal's own, the waiting parts of another host
/// session and of another principal, and a memory of a workspace that a `reach` mapped, which a Find of the alias answers.
/// Nor does it tell the place of the memory it shows in the store.
#[tokio::test]
async fn no_prompt_holds_what_the_binding_may_not_read_or_did_not_hand_in() {
    let daemon = Daemon::start().await;
    let marked = |what: &str| format!("delta marked as {what}");
    let texts = ["visible", "retired", "rejected", "own", "mapped"].map(marked);
    let [visible, retired, rejected, own, mapped] = &texts;
    let rule = |name, text, writer| SeedStatement::Put {
        name,
        memory: SeedMemory::tool("PROJECT_RULES", text),
        writer,
    };
    let of = |name, text| rule(name, text, "agent:test");
    let shown = seeded(&daemon, "ws-alpha", &of("visible", visible)).await;
    let gone = seeded(&daemon, "ws-alpha", &of("retired", retired)).await;
    let retire = SeedStatement::Retire {
        memory: &gone,
        writer: "agent:test",
    };
    seeded(&daemon, "ws-alpha", &retire).await;
    let hidden = seeded(&daemon, "ws-alpha", &of("rejected", rejected)).await;
    let root = Path::new(ALPHA_ROOT);
    (daemon.dispose(root, &hidden.object_id, "explicit_reject", "rejected")).await;
    let ended = daemon.ended_connections().await;
    let theirs = bind_request("s", &[2], "ws-alpha", "p-2");
    let note = rule("own", own, "p-2");
    let note = seed_as(&daemon.config(), &theirs, &note, SeedStanding::Own).await;
    note.expect("a note of the other principal's own");
    daemon.await_ended_connections(ended + 1).await;
    seeded(&daemon, "ws-beta", &of("mapped", mapped)).await;
    for (names, text) in [
        (
            ["ws-alpha", "p-1", "s-2"],
            "delta marked as another session's",
        ),
        (
            ["ws-alpha", "p-2", "s-1"],
            "delta marked as another principal's",
        ),
    ] {
        let other = Host::bind(&daemon, names).await;
        assert_eq!(other.offer(&[("a-part", "user", text)]).await, "accepted");
    }

    let mut bind = bind_of(["ws-alpha", "p-1", "s-1"]);
    bind.sources.push("notes".to_owned());
    bind.operations.push("reach".to_owned());
    let mut host = Host::on(daemon.gateway(), &bind).await;
    let reach = reach_of(&host.handle, &[("notes", "ws-beta")]);
    let reached = json!(host.gateway.reach(&reach).await);
    assert_eq!(reached["outcome"], "reached", "{reached}");
    let mut request = find_request(&host.handle, "mapped", 4);
    request.sources = vec!["notes".to_owned()];
    let of_the_alias = json!(host.gateway.find(&request, Received::now()).await);
    assert_eq!(of_the_alias["results"].as_array().map(Vec::len), Some(1));
    // The second part names an ordinal by which the daemon would shorten an id, so the prompt keeps the memory's own.
    let berth = ("a-berth", "user", "the first berth is named m1");
    let kite = ("a-kite", "user", KITE);
    assert_eq!(host.offer(&[kite, berth]).await, "accepted");
    let work = host.work().await;
    let prompt: Value = serde_json::from_str(&work.prompt).unwrap();
    let memory = json!({"id": shown.object_id, "category": "PROJECT_RULES", "content": visible, "can_replace": false,
        "user_statement": false});
    assert_eq!(prompt["existing_memories"], json!([memory]));
    let leased = json!(work).to_string();
    assert!(leased.contains(KITE), "{leased}");
    assert!(leased.contains(visible.as_str()), "{leased}");
    assert_eq!(leased.matches("delta marked as").count(), 1, "{leased}");
}

/// While a lease stands, a second host session of the same workspace and principal whose part waits is `idle`, and another
/// principal of the workspace is leased its own part: the daemon holds one lease for a workspace and a principal. Each
/// binding lists `capture` and `infer` alone, which is all that a `capture` needs.
#[tokio::test]
async fn a_lease_keeps_the_work_of_its_own_principal_alone_waiting() {
    let daemon = Daemon::start().await;
    let mut hosts = Vec::new();
    for (names, text) in [
        (["ws-alpha", "p-1", "s-1"], KITE),
        (["ws-alpha", "p-1", "s-2"], LAMP),
        (["ws-alpha", "p-2", "s-1"], "beta"),
    ] {
        let mut bind = bind_of(names);
        bind.operations = ["capture", "infer"].map(str::to_owned).to_vec();
        let host = Host::on(daemon.gateway(), &bind).await;
        assert_eq!(host.offer(&[("a-part", "user", text)]).await, "accepted");
        hosts.push(host);
    }
    let [first, second, other] = &hosts[..] else {
        panic!("three hosts");
    };
    let leased = first.work().await;
    assert_eq!(second.word(work()).await, "idle");
    assert_eq!(sources(&other.work().await), ["beta"]);
    assert_eq!(first.hands_back(&leased, &[KITE]).await, "taken");
    assert_eq!(sources(&second.work().await), [LAMP]);
    let finding = Host::bind(&daemon, ["ws-alpha", "p-1", "s-3"]).await;
    assert_eq!(finding.summaries("delta").await, [stated(KITE)]);
}

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// Whether the test ran in a child whose user tier is a file of its own: the daemon of [`in_process`] asks the user's file
/// that the environment names, which may turn capture off.
fn ran_in_a_child(test: &str) -> bool {
    const CHILD: &str = "EIDNARA_TEST_PORTABLE_LEASES_CHILD";
    let is_the_child = std::env::var_os(CHILD).is_some();
    if !is_the_child {
        run_with_user_tier(&format!("leases::{test}"), CHILD, "{}");
    }
    !is_the_child
}

/// A daemon in this process, whose queue reads a wall clock that the test steps, with the gateways' configuration on it.
async fn in_process() -> (Arc<KernelDaemon>, InProcess, GatewayConfig) {
    let daemon = Arc::new(KernelDaemon::start().await);
    let host = InProcess::start(Arc::clone(&daemon), None).await;
    let config = GatewayConfig::new(&host.connection_file)
        .with_home(None)
        .with_reserved_probe("/no-reserved-path");
    (daemon, host, config)
}

/// Nine outputs that the daemon cannot use each end their lease with `taken`, and behind the ninth the part is given up: its
/// text is gone from the queue, no `work` gives it out again, and handed in once more it is `accepted`, makes no row and
/// stays given up.
/// The clock steps 18 hours behind each: past every wait of the queue, and in all short of the seven days at which a part
/// can expire. The gateway asks as a caller whose user sees no notice, so the count of what was given up still waits for the
/// next caller that has one, a plugin's. A second part is handed in ahead of the ninth output and waits beside the first:
/// the ninth is `taken` like the eight ahead of it, and the next `work` holds the second part alone.
#[tokio::test]
async fn a_part_is_given_up_at_the_ninth_output_that_cannot_be_used() {
    if ran_in_a_child("a_part_is_given_up_at_the_ninth_output_that_cannot_be_used") {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (daemon, in_process, config) = in_process().await;
    let bind = bind_of(["ws-alpha", "p-1", "s-1"]);
    let host = Host::on(Gateway::new(config), &bind).await;
    let kite = [("a-kite", "user", KITE)];
    assert_eq!(host.offer(&kite).await, "accepted");
    for output in 1..=9 {
        let (_, text, _) = &queued(daemon.data_home())[0];
        assert_eq!(text, KITE, "ahead of output {output}");
        if output == 9 {
            assert_eq!(host.offer(&[("a-lamp", "user", LAMP)]).await, "accepted");
        }
        let leased = host.work().await;
        assert_eq!(sources(&leased), [KITE], "{output}");
        let unusable = result_of(&leased.work_id, "no extraction");
        assert_eq!(host.word(unusable).await, "taken", "{output}");
        if output == 9 {
            let other = host.work().await;
            assert_eq!(sources(&other), [LAMP]);
            assert_eq!(host.hands_back(&other, &[LAMP]).await, "taken");
        }
        clock.step(18 * HOUR_MS);
    }
    let given_up = gone("extraction_failed");
    let rows = queued(daemon.data_home());
    assert_eq!((&rows[0], rows.len()), (&given_up, 2));
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(host.offer(&kite).await, "accepted");
    assert_eq!(host.word(work()).await, "idle");
    let rows = queued(daemon.data_home());
    assert_eq!((&rows[0], rows.len()), (&given_up, 2));
    let next =
        json!({"method": "memory.capture.next", "session_id": SESSION, "model": "test/model"});
    let next = daemon.call(next).await;
    assert_eq!(next["given_up"], 1, "{next}");
    host.gateway.close().await;
    in_process.stop().await;
}

/// An outcome ends its lease and stores nothing: it is `taken`, the same one again is `expired`, the text of each part still
/// waits and the store's tip stands. The parts are leased again once a wait has passed that the clock is stepped over:
/// behind `cancelled` the same piece whole, in the same words, and behind `failed` and `refused` each part in a piece of its
/// own, whose `system` is the first one's. The output that comes back under that second lease is stored once, and then no
/// result under the first one is taken. An output that is no JSON goes the way of `refused`, each part in a piece of its own.
/// It and `refused` are one counted failure of each of the two parts, and `cancelled` and `failed` are none.
#[tokio::test]
async fn an_outcome_stores_nothing_and_its_parts_are_leased_again() {
    if ran_in_a_child("an_outcome_stores_nothing_and_its_parts_are_leased_again") {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (daemon, in_process, config) = in_process().await;
    for (outcome, again) in [
        ("cancelled", &[KITE, LAMP][..]),
        ("failed", &[KITE]),
        ("refused", &[KITE]),
        ("unusable", &[KITE]),
    ] {
        let bind = bind_of(["ws-alpha", outcome, "s-1"]);
        let host = Host::on(Gateway::new(config.clone()), &bind).await;
        let parts = [("a-kite", "user", KITE), ("a-lamp", "user", LAMP)];
        assert_eq!(host.offer(&parts).await, "accepted");
        let first = host.work().await;
        assert_eq!(sources(&first), [KITE, LAMP]);
        let tip = daemon.tip();
        let result = match outcome {
            "unusable" => result_of(&first.work_id, "no JSON"),
            _ => outcome_of(&first.work_id, outcome),
        };
        assert_eq!(host.word(result.clone()).await, "taken", "{outcome}");
        assert_eq!(host.word(result).await, "expired", "{outcome}");
        assert_eq!(host.word(work()).await, "idle", "{outcome}");
        let counted = u32::from(matches!(outcome, "refused" | "unusable"));
        let failures = failures(daemon.data_home());
        assert_eq!(failures[failures.len() - 2..], [counted; 2], "{outcome}");
        let waiting = queued(daemon.data_home())
            .into_iter()
            .map(|(_, text, _)| text);
        let waiting: Vec<String> = waiting.collect();
        assert_eq!(waiting[waiting.len() - 2..], [KITE, LAMP], "{outcome}");
        assert_eq!(host.found("delta gamma").await, [], "{outcome}");
        assert_eq!(daemon.tip(), tip, "{outcome}");
        assert_eq!(host.offer(&parts).await, "accepted");
        assert_eq!(queued(daemon.data_home()).len(), waiting.len());

        clock.step(2_000);
        let second = host.work().await;
        assert_eq!(sources(&second), again, "{outcome}");
        assert_eq!(second.system, first.system);
        assert_eq!(second.prompt == first.prompt, outcome == "cancelled");
        // The late output quotes the other part, so that what is found behind the second one tells whose it is.
        assert_eq!(host.hands_back(&first, &[LAMP]).await, "expired");
        assert_eq!(host.found("delta gamma").await, [], "{outcome}");
        assert_eq!(host.hands_back(&second, &[KITE]).await, "taken");
        assert_eq!(host.hands_back(&first, &[LAMP]).await, "expired");
        let stands = host.summaries("delta gamma").await;
        assert_eq!(stands, [stated(KITE)], "{outcome}");
        if outcome == "cancelled" {
            assert_eq!(host.word(work()).await, "idle");
        } else {
            let third = host.work().await;
            assert_eq!(sources(&third), [LAMP], "{outcome}");
            assert_eq!(third.system, first.system);
        }
        host.gateway.close().await;
    }
    in_process.stop().await;
}

/// How long a piece of one part waits behind each outcome, in seconds of the stepped clock: twice as long behind each, from
/// one second to 128; and behind each third end in place of that, behind `refused` six hours, and behind `failed` half an
/// hour and twice as long each time up to six hours while no other piece of the host session was answered, and six hours at
/// once where one was. A `refused` counts among the three that a `failed` makes. Four seconds ahead of the end of each wait
/// of eight or more the piece is still given to nobody.
#[tokio::test]
async fn a_piece_waits_behind_each_outcome_as_the_wire_document_states() {
    if ran_in_a_child("a_piece_waits_behind_each_outcome_as_the_wire_document_states") {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (_daemon, in_process, config) = in_process().await;
    let failed = [
        1, 2, 1_800, 8, 16, 3_600, 64, 128, 7_200, 128, 128, 14_400, 128, 128, 21_600,
    ];
    for (principal, outcomes, is_answered, waits) in [
        (
            "p-1",
            &["cancelled"][..],
            false,
            &[1, 2, 4, 8, 16, 32, 64, 128, 128][..],
        ),
        ("p-2", &["failed"], false, &failed),
        ("p-3", &["failed"], true, &[1, 2, 21_600]),
        (
            "p-4",
            &["refused"],
            false,
            &[1, 2, 21_600, 8, 16, 21_600, 64, 128],
        ),
        (
            "p-5",
            &["refused", "failed", "failed"],
            false,
            &[1, 2, 1_800],
        ),
    ] {
        let bind = bind_of(["ws-alpha", principal, "s-1"]);
        let host = Host::on(Gateway::new(config.clone()), &bind).await;
        assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
        let mut leased = host.work().await;
        for (count, wait) in waits.iter().enumerate() {
            let result = outcome_of(&leased.work_id, outcomes[count % outcomes.len()]);
            assert_eq!(host.word(result).await, "taken", "{principal}, {count}");
            if is_answered && count == 0 {
                assert_eq!(host.offer(&[("a-lamp", "user", LAMP)]).await, "accepted");
                let other = host.work().await;
                assert_eq!(host.hands_back(&other, &[LAMP]).await, "taken");
            }
            let left = (*wait).min(4) * 1_000;
            clock.step(wait * 1_000 - left);
            if *wait >= 8 {
                assert_eq!(host.word(work()).await, "idle", "{principal}, {count}");
            }
            clock.step(left);
            leased = host.work().await;
            assert_eq!(sources(&leased), [KITE], "{principal}, {count}");
        }
        host.gateway.close().await;
    }
    in_process.stop().await;
}

/// Two parts of one piece each end with `failed`, `failed` and `refused`. No rest follows the third end, though the three
/// are as many as bring one: a `refused` rests a part by the count of its own kind alone. Past the longest wait that is no
/// rest, 128 seconds, one piece holds both again. The same three ends in the order `refused`, `failed`, `failed` bring a
/// rest, which the test of the waits holds.
#[tokio::test]
async fn a_refusal_behind_two_failed_ends_rests_no_part_and_the_parts_come_back_together() {
    if ran_in_a_child(
        "a_refusal_behind_two_failed_ends_rests_no_part_and_the_parts_come_back_together",
    ) {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (_daemon, in_process, config) = in_process().await;
    let bind = bind_of(["ws-alpha", "p-1", "s-1"]);
    let host = Host::on(Gateway::new(config), &bind).await;
    let parts = [("a-kite", "user", KITE), ("a-lamp", "user", LAMP)];
    assert_eq!(host.offer(&parts).await, "accepted");
    for (outcome, pieces) in [
        ("failed", &[&[KITE, LAMP][..]][..]),
        ("failed", &[&[KITE], &[LAMP]]),
        ("refused", &[&[KITE], &[LAMP]]),
    ] {
        for piece in pieces {
            let leased = host.work().await;
            assert_eq!(sources(&leased), *piece, "{outcome}");
            let result = outcome_of(&leased.work_id, outcome);
            assert_eq!(host.word(result).await, "taken", "{outcome}");
        }
        clock.step(128_000);
    }
    assert_eq!(sources(&host.work().await), [KITE, LAMP]);
    host.gateway.close().await;
    in_process.stop().await;
}

/// The ninth `refused` gives a part up, as the ninth output that cannot be used does, and a `cancelled` and a `failed` ahead
/// of each of the last four count for none of the nine. The clock steps seven hours behind each: past every wait of the
/// queue, and in all short of the seven days at which a part can expire.
#[tokio::test]
async fn a_part_is_given_up_at_the_ninth_refusal_and_no_other_outcome_counts() {
    if ran_in_a_child("a_part_is_given_up_at_the_ninth_refusal_and_no_other_outcome_counts") {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (daemon, in_process, config) = in_process().await;
    let bind = bind_of(["ws-alpha", "p-1", "s-1"]);
    let host = Host::on(Gateway::new(config), &bind).await;
    let kite = [("a-kite", "user", KITE)];
    assert_eq!(host.offer(&kite).await, "accepted");
    let others = ["cancelled", "failed"].repeat(4);
    let ahead = ["refused"; 5].into_iter();
    let behind = others.chunks(2).flat_map(|two| [two[0], two[1], "refused"]);
    for (count, outcome) in ahead.chain(behind).enumerate() {
        let (_, text, _) = &queued(daemon.data_home())[0];
        assert_eq!(text, KITE, "ahead of outcome {count}");
        let leased = host.work().await;
        let result = outcome_of(&leased.work_id, outcome);
        assert_eq!(host.word(result).await, "taken", "{count}");
        clock.step(7 * HOUR_MS);
    }
    let given_up = [gone("model_failed")];
    assert_eq!(queued(daemon.data_home()), given_up);
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(host.offer(&kite).await, "accepted");
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(queued(daemon.data_home()), given_up);
    host.gateway.close().await;
    in_process.stop().await;
}

/// A part that waited for more than seven days expires unread at an `offer` of its queue, where a binding of that queue has
/// asked for work for an hour: its text is gone, its own session's `work` is `idle`, and no answer of a `capture` tells of
/// it. The `offer` an hour ahead, at an age past the seven days as well, is the control: nobody had asked for an hour, and it
/// waits. The first `offer` behind the long step expires nothing in any case, since the daemon passes over such a step once.
#[tokio::test]
async fn a_part_that_waits_for_more_than_seven_days_can_expire_unread() {
    if ran_in_a_child("a_part_that_waits_for_more_than_seven_days_can_expire_unread") {
        return;
    }
    let _clock = CLOCK.lock().await;
    let mut clock = ClockSteps::default();
    let (daemon, in_process, config) = in_process().await;
    let bind = |session| bind_of(["ws-alpha", "p-1", session]);
    let host = Host::on(Gateway::new(config.clone()), &bind("s-1")).await;
    let later = Host::on(Gateway::new(config.clone()), &bind("s-2")).await;
    let asking = Host::on(Gateway::new(config), &bind("s-3")).await;
    assert_eq!(host.offer(&[("a-kite", "user", KITE)]).await, "accepted");
    clock.step(7 * DAY_MS + HOUR_MS);
    assert_eq!(later.offer(&[("a-lamp", "user", LAMP)]).await, "accepted");
    clock.step(HOUR_MS);
    assert_eq!(asking.word(work()).await, "idle");
    assert_eq!(later.offer(&[("a-bell", "user", "beta")]).await, "accepted");
    let waiting = [waits(KITE), waits(LAMP), waits("beta")];
    assert_eq!(queued(daemon.data_home()), waiting);
    clock.step(HOUR_MS);
    assert_eq!(later.offer(&[("a-gull", "user", "zeta")]).await, "accepted");
    let expired = [
        gone("source_expired"),
        waits(LAMP),
        waits("beta"),
        waits("zeta"),
    ];
    assert_eq!(queued(daemon.data_home()), expired);
    assert_eq!(host.word(work()).await, "idle");
    assert_eq!(sources(&later.work().await), [LAMP, "beta", "zeta"]);
    for gateway in [host.gateway, later.gateway, asking.gateway] {
        gateway.close().await;
    }
    in_process.stop().await;
}
