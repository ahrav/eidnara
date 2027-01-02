//! Pairs of stores that differ in hidden records alone, asked the same questions through the portable gateway.
//!
//! The contract says of a record the caller may not see: "No such record shapes a byte of an answer that the provider
//! gives before the deadline ends its work" (`docs/portable-contract.md`, "What no answer reveals"). The isolation target
//! asserts named cases of it. This target holds it as a relation between two stores: store A holds a caller's visible
//! records, store B holds the same records and, written behind them, records of one hidden kind, worded to outrank the
//! visible ones. Both are asked the same Binds, Finds and Reads through `eidnara-host gateway` under versions 1 and 2 and
//! through its tool mode, and each answer line of A has to equal B's byte for byte, a Bind's handle apart. Two controls
//! stand beside the hidden kinds: two equal stores, whose answers are equal, and a store B with further visible records,
//! some of whose answers have to differ.
//!
//! Each store is a data root with a daemon of its own, which this crate's `eidnara-host start` starts with a development
//! payload. An answer's time is not compared.
//!
//! Like the other targets that start a real build's daemon with no switch, this file compiles for Linux on x86-64 with
//! glibc alone.
//!
//! Run, with the count of questions a kind in the output:
//!
//! `cargo +1.98 nextest run --profile ci --locked -p daemon --test hidden_pairs --success-output final`

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use daemon::kernel_route_fixtures::{commit_request, route_identity};
use host_runtime::{CONNECTION_FILE_NAME, Client, RouteTarget, TargetKind, runtime_dir_path};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use support::direct_host::{request_json, wait_for_store};
use support::gateway_process::{GatewayProcess, answer_in, ended, erase_command};
use support::held_calls::Scene;

/// The caller's workspace, the caller and a second principal of it, and two further workspaces. The last has the name of
/// the alias [`ALIAS`], so a gateway that takes an alias for a workspace's id meets its records.
const WORKSPACE: &str = "ws-pairs";
const CALLER: &str = "alice";
const OTHER: &str = "bob";
const ELSEWHERE: &str = "ws-pairs-other";
const TEAM: &str = "team";

/// The source name that the questions of the alias kinds name beside `memory`.
const ALIAS: &str = TEAM;

/// Made-up words: every record holds `ALL`, half of the visible ones and every hidden one hold `HALF`, and the hidden
/// ones alone hold `BAIT`. The best hidden record so holds more terms of a query with `BAIT` than any visible one, and as
/// many as the best visible one of any other query of made-up words, ahead of which it ranks as the newer.
const ALL: &str = "zorvex";
const HALF: &str = "quillon";
const BAIT: &str = "brantik";

/// One word for each of the plain visible records.
const UNIQUE: [&str; 12] = [
    "balark", "cemund", "dinoth", "fesril", "gomave", "hulbex", "jiqorn", "kepwyd", "lutazi",
    "morvep", "nuxile", "pyrost",
];

/// How many visible records each store holds: the plain ones, and a corrected, a stale and an own one.
const VISIBLE: usize = UNIQUE.len() + 3;

/// How many records of its kind store B holds beside the visible ones, written behind them. A corrected record's earlier
/// text is no record of its own.
const HIDDEN: usize = 3;

const QUERIES: [&str; 10] = [
    "zorvex",
    "quillon",
    "brantik",
    "zorvex quillon",
    "zorvex brantik",
    "zorvex quillon brantik",
    "dinoth",
    "dinoth brantik",
    "",
    "the of",
];

const LIMITS: [u32; 3] = [1, 8, 32];

/// The scan bounds of the gateways; `None` leaves the default. A scan counts each visible record under version 2, and
/// under version 1, which serves no record of one principal's own, one less. So one record more shows at `VISIBLE - 1`
/// under version 1 and at `VISIBLE` under version 2.
const BOUNDS: [Option<usize>; 3] = [None, Some(VISIBLE - 1), Some(VISIBLE)];

/// The scan bounds of the tool mode.
const TOOL_BOUNDS: [Option<usize>; 2] = [None, Some(VISIBLE - 1)];

/// What store B holds beside the visible records.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// Nothing: the control whose answers have to be equal.
    Equal,
    /// Records the caller may see: the control some of whose answers have to differ.
    VisibleExtra,
    /// Every record of the workspace, behind the user's file that turns memory off: store A holds none.
    MemoryOff,
    OtherWorkspace,
    OtherPrincipalOwn,
    Retired,
    Rejected,
    Contradicted,
    Quarantined,
    Erased,
    /// The bait stands in the earlier text of a visible record that was corrected.
    EarlierText,
    SecretSensitivity,
    /// Records of a workspace under an alias that the Bind does not list.
    UnlistedSource,
    /// Records of a workspace under an alias that the Bind lists and no `reach` maps. A Bind of version 1 lists no
    /// alias, so there this kind and the next ask what [`Self::UnlistedSource`] asks, and the tool mode sends no `reach`,
    /// so there the next asks what this one asks.
    UnreachedAlias,
    /// Records of a workspace under an alias that a `reach` mapped and an `end` ended, on a gateway of version 2.
    EndedGrant,
}

impl Kind {
    /// Whether the hidden records stand under an alias, which the questions then name too.
    fn uses_alias(self) -> bool {
        matches!(
            self,
            Self::UnlistedSource | Self::UnreachedAlias | Self::EndedGrant
        )
    }

    /// Whether a Bind of `version` lists the alias among its sources.
    fn lists_alias(self, version: u32) -> bool {
        version == 2 && matches!(self, Self::UnreachedAlias | Self::EndedGrant)
    }
}

/// A record as a Read names it.
struct Record {
    key: String,
    revision: u64,
}

/// The records of a store: those the caller may see, and those of the pair's kind.
#[derive(Default)]
struct Laid {
    visible: Vec<Record>,
    hidden: Vec<Record>,
}

/// The daemon's start with a configuration home of the store's own, which [`Scene::start`] does not name: the daemon
/// reads the user's file there. No file stands in it but the one that [`turn_memory_off`] writes.
fn start(scene: &Scene) {
    let payload = scene.scratch.path().join("payload");
    let payload = payload.to_str().expect("a UTF-8 path");
    let mut command = scene.command(&["start", "--payload-dir", payload]);
    command.env("XDG_CONFIG_HOME", scene.scratch.path().join("config"));
    let (_, record, said) = ended(command);
    let started: Value = serde_json::from_str(&record).unwrap_or(Value::Null);
    assert_eq!(
        (&started["ok"], &started["state"]),
        (&json!(true), &json!("running")),
        "the daemon did not start: {record} {said}"
    );
}

/// Turns memory off in the user's file. The daemon reads the file when a route is bound, so the gateways that bind
/// behind this reach no memory.
fn turn_memory_off(scene: &Scene) {
    let directory = scene.scratch.path().join("config/eidnara");
    std::fs::create_dir_all(&directory).expect("the configuration's directory");
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(directory.join("eidnara.jsonc"), off).expect("the user's file");
}

/// Has the operator's command erase `record` of the caller's workspace, and takes its first answer. That stands
/// behind the commit that overwrites and retires the record's rows, so from there on nobody may be shown the record.
/// It is `done`, or `pending` with one of two causes, by which a file may still hold the text: `claim_artifacts` for
/// one that the daemon published of the record, and `write_ahead_log` for a store's log that the daemon has yet to
/// write back. No answer to a Find or a Read asks a published file, and a read of a store takes each row as the commit
/// left it. The two calls that these make to the daemon, `Wire::read` and `Wire::chain` in
/// `crates/portable-gateway/src/route.rs`, ask `kernel.read` for decisions and `kernel.chain` for the revisions of a
/// decision.
fn erase(scene: &Scene, record: &Record) {
    let args = ["--workspace", WORKSPACE, "--key", &record.key];
    let args = [&args[..], &["--operator", "operator"]].concat();
    let (_, answer, said) = ended(erase_command(&scene.data_root(), &args));
    let erase: Value = serde_json::from_str(&answer).unwrap_or(Value::Null);
    let cause = erase["cause"].as_str();
    let applied = match erase["state"].as_str() {
        Some("pending") => matches!(cause, Some("claim_artifacts" | "write_ahead_log")),
        state => state == Some("done"),
    };
    assert!(applied, "the erase of {}: {answer} {said}", record.key);
}

/// The writer of a store: one client of its daemon, which holds one of the daemon's connections until it is dropped.
/// It writes through a plugin's route, as the memory tool does, at the root that the gateway gives an unmapped workspace.
struct Writer {
    client: Client,
}

impl Writer {
    /// Connects to the daemon of `scene` and waits until its stores are ready.
    async fn connect(scene: &Scene) -> Self {
        let directory = runtime_dir_path(Some(&scene.data_root()));
        let directory = directory.expect("the runtime directory's path");
        let client = Client::connect(directory.join(CONNECTION_FILE_NAME)).await;
        let client = client.expect("the writer connects");
        let writer = Self { client };
        let route = writer.route(WORKSPACE, None).await;
        wait_for_store(&writer.client, route, "writer").await;
        writer
    }

    async fn route(&self, workspace: &str, person: Option<&str>) -> host_runtime::ClientRoute {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(&unmapped_root(workspace), "opencode", "writer");
        identity.principal = person.map(str::to_owned);
        let route = self.client.open_route(target, identity).await;
        route.expect("a route opens")
    }

    /// Commits `operation` under `key` on a route of `workspace` that names `person`.
    async fn commit(&self, workspace: &str, person: Option<&str>, key: &str, operation: Value) {
        let route = self.route(workspace, person).await;
        let root = unmapped_root(workspace);
        let request = commit_request(&root, "writer", key, vec![operation], vec![]);
        let answer = request_json(&self.client, route, request).await;
        self.client.close_route(route).await.expect("route closes");
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    }

    /// Writes the memory `name` with `text` to `workspace` in the name of `person`, the decision's further members from
    /// `more`.
    async fn put(
        &self,
        workspace: &str,
        person: &str,
        name: &str,
        text: &str,
        more: Value,
    ) -> Record {
        let mut spec = spec(name, 1, text);
        for (member, value) in more.as_object().expect("an object") {
            spec[member] = value.clone();
        }
        let insert = json!({"op": "insert_decision", "spec": spec});
        self.commit(workspace, Some(person), &format!("put-{name}"), insert)
            .await;
        Record {
            key: format!("mem-{name}"),
            revision: 1,
        }
    }

    /// Records `event` on `record` of the caller's workspace.
    async fn dispose(&self, record: &Record, event: &str) {
        let mut operation = json!({"op": "disposition", "object_id": record.key, "event": event});
        if event == "contradict" {
            let commit = "0123456789abcdef0123456789abcdef01234567";
            operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": commit});
        }
        let key = format!("{event}-{}", record.key);
        self.commit(WORKSPACE, None, &key, operation).await;
    }
}

/// The spec of the memory `name` at `revision`, as the memory tool writes a decision.
fn spec(name: &str, revision: u64, text: &str) -> Value {
    json!({
        "decision_id": format!("dec-{name}"), "object_id": format!("mem-{name}"), "domain_id": "memory",
        "decision_kind": "DECISION", "payload": {"summary": text, "rationale": ""},
        "source_id": "eidnara_memory", "source_revision": revision,
    })
}

/// Writes the [`VISIBLE`] visible records: the plain ones, a corrected one, one marked stale and one of the caller's own.
/// With `bait_earlier` the corrected record's first text holds the bait.
async fn lay_visible(writer: &Writer, bait_earlier: bool) -> Vec<Record> {
    let mut records = Vec::new();
    for (index, unique) in UNIQUE.iter().enumerate() {
        let (person, half) = match index % 2 {
            0 => (CALLER, HALF),
            _ => (OTHER, "plain"),
        };
        let text = format!("{ALL} {half} {unique} ledger entry {index}");
        let name = format!("v-{index:02}");
        records.push(writer.put(WORKSPACE, person, &name, &text, json!({})).await);
    }
    let bait = if bait_earlier {
        format!("{HALF} {BAIT} ")
    } else {
        String::new()
    };
    let earlier = format!("{ALL} {bait}earlier wording dulcet");
    let first = writer
        .put(WORKSPACE, CALLER, "v-earlier", &earlier, json!({}))
        .await;
    let text = format!("{ALL} {HALF} corrected wording kelmar");
    let supersede = json!({
        "op": "supersede_decision", "replaced_object_id": first.key, "spec": spec("v-corrected", 2, &text),
    });
    writer
        .commit(WORKSPACE, Some(CALLER), "correct", supersede)
        .await;
    records.push(Record {
        revision: 2,
        ..first
    });
    let text = format!("{ALL} stale wording ombret");
    let stale = writer
        .put(WORKSPACE, OTHER, "v-stale", &text, json!({}))
        .await;
    writer.dispose(&stale, "mark_stale").await;
    records.push(stale);
    let text = format!("{ALL} {HALF} private wording of alice sennik");
    let own = json!({"principal_only": true});
    records.push(writer.put(WORKSPACE, CALLER, "v-own", &text, own).await);
    assert_eq!(records.len(), VISIBLE);
    records
}

/// Writes the [`HIDDEN`] records of `kind`, none for a kind that has none of its own.
async fn lay_hidden(writer: &Writer, kind: Kind) -> Vec<Record> {
    let mut records = Vec::new();
    if matches!(kind, Kind::Equal | Kind::EarlierText) {
        return records;
    }
    let workspace = match kind {
        Kind::OtherWorkspace => ELSEWHERE,
        _ if kind.uses_alias() => TEAM,
        _ => WORKSPACE,
    };
    let more = match kind {
        Kind::OtherPrincipalOwn => json!({"principal_only": true}),
        Kind::SecretSensitivity => json!({"sensitivity": "secret"}),
        _ => json!({}),
    };
    for (index, unique) in UNIQUE[..HIDDEN].iter().enumerate() {
        let text = format!("{ALL} {HALF} {BAIT} {unique} shadow entry {index}");
        let name = format!("h-{index:02}");
        let record = writer
            .put(workspace, OTHER, &name, &text, more.clone())
            .await;
        match kind {
            Kind::Retired => {
                let retire = json!({"op": "retire_decision", "object_id": record.key});
                let key = format!("retire-{name}");
                writer.commit(WORKSPACE, None, &key, retire).await;
            }
            Kind::Rejected => writer.dispose(&record, "explicit_reject").await,
            Kind::Contradicted => writer.dispose(&record, "contradict").await,
            Kind::Quarantined => writer.dispose(&record, "quarantine").await,
            _ => {}
        }
        records.push(record);
    }
    records
}

/// Starts a store of a pair of `kind` and writes its records, those of the kind in store B alone.
async fn lay(kind: Kind, is_b: bool) -> (Scene, Laid) {
    let scene = Scene::new();
    start(&scene);
    let mut laid = Laid::default();
    let writer = Writer::connect(&scene).await;
    if is_b || kind != Kind::MemoryOff {
        laid.visible = lay_visible(&writer, is_b && kind == Kind::EarlierText).await;
    }
    if is_b {
        laid.hidden = lay_hidden(&writer, kind).await;
    }
    drop(writer);
    if kind == Kind::Erased {
        // Beside each other, since each waits some seconds for that pass.
        std::thread::scope(|threads| {
            for record in &laid.hidden {
                threads.spawn(|| erase(&scene, record));
            }
        });
    }
    if kind == Kind::MemoryOff {
        turn_memory_off(&scene);
    }
    (scene, laid)
}

/// What two stores answered to the same questions: how many were asked, how many Reads store A answered with a content,
/// how many answers differed, and the first question whose answers did, with both.
#[derive(Default)]
struct Tally {
    asked: usize,
    served: usize,
    differed: usize,
    first: Option<String>,
}

impl Tally {
    /// Counts `answers`, store A's and store B's, to `question`, and compares them byte for byte. It fails on a question
    /// that store A refuses, since two refusals are equal whatever the stores hold.
    fn compare(&mut self, question: &str, answers: &[String; 2]) {
        let [a, b] = answers;
        // Read as JSON, since a record's text can hold what looks like a member.
        let reply: Value = serde_json::from_str(a).expect("an answer line is JSON");
        let called = &reply["result"];
        let called = called["content"].is_array().then(|| answer_in(called));
        let answer = called.as_ref().unwrap_or(&reply);
        // A member that is there counts, whatever its value.
        let refused = [answer.get("refusal"), reply.get("error")].map(|member| member.is_some());
        assert_eq!(refused, [false; 2], "{question}\n  A: {a}");
        self.asked += 1;
        self.served += usize::from(answer["outcome"] == "content");
        if a != b {
            self.differed += 1;
            self.first
                .get_or_insert_with(|| format!("{question}\n  A: {a}\n  B: {b}"));
        }
    }
}

/// A bound answer with the value of its member `handle` masked, and that value. The handle alone may differ between two
/// stores, so its text is masked at that one place and nowhere else.
fn unhandled(answer: &str) -> (String, String) {
    let bound: Value = serde_json::from_str(answer).expect("an answer line is JSON");
    let handle = bound["handle"].as_str();
    let handle = handle.unwrap_or_else(|| panic!("no binding: {answer}"));
    let member = format!(r#""handle":"{handle}""#);
    assert_eq!(answer.matches(&member).count(), 1, "{answer}");
    let masked = answer.replace(&member, r#""handle":"<handle>""#);
    (masked, handle.to_owned())
}

/// The bodies of the Finds of a binding: every query at every limit over each set of sources.
fn finds(source_sets: &[Vec<&str>]) -> Vec<Value> {
    let candidates = json!([
        {"source": "host_records", "key": "host-a", "revision": 7, "fields": ["zorvex quillon host record alpha"]},
        {"source": "host_records", "key": "host-b", "revision": 8, "fields": ["zorvex host record beta"]},
        {"source": "host_records", "key": "host-c", "revision": 9, "fields": ["dinoth host record gamma"]},
    ]);
    let mut bodies = Vec::new();
    for sources in source_sets {
        for query in QUERIES {
            for limit in LIMITS {
                let id = format!("f-{}", bodies.len());
                let mut body = json!({"request_id": id, "query": query, "sources": sources, "limit": limit,
                    "deadline_ms": 5000});
                if sources.contains(&"host_records") {
                    body["candidates"] = candidates.clone();
                }
                bodies.push(body);
            }
        }
    }
    bodies
}

/// The bodies of the Reads of a binding under each of `sources`: each visible record at its revision and at another, the
/// earlier one of a corrected record, each hidden one at its revision or at the next in turn, and a key that was never
/// written.
fn reads(laid: &Laid, sources: &[&str]) -> Vec<Value> {
    let visible = laid.visible.iter().flat_map(|Record { key, revision }| {
        let another = if *revision == 1 { 2 } else { revision - 1 };
        [(&**key, *revision), (&**key, another)]
    });
    let hidden = (laid.hidden.iter().zip([0, 1].into_iter().cycle()))
        .map(|(record, on)| (&*record.key, record.revision + on));
    let asked: Vec<(&str, u64)> = visible
        .chain(hidden)
        .chain([("mem-never-written", 1)])
        .collect();
    let mut bodies = Vec::new();
    for source in sources {
        for (key, revision) in &asked {
            let id = format!("r-{}", bodies.len());
            bodies.push(
                json!({"request_id": id, "source": source, "key": key, "revision": revision,
                "deadline_ms": 5000}),
            );
        }
    }
    bodies
}

/// One gateway on each store of a pair, both started with the same arguments, and the tally of their answers.
struct Asked {
    gateways: [GatewayProcess; 2],
    tally: Tally,
}

impl Asked {
    fn start(pair: &Pair, args: &[String]) -> Self {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let stores = [&pair.a, &pair.b];
        Self {
            gateways: stores.map(|store| GatewayProcess::start(&store.data_root(), &args)),
            tally: Tally::default(),
        }
    }

    /// The answer lines to `lines`, one for each store.
    fn answers(&mut self, lines: [String; 2]) -> [String; 2] {
        for (gateway, line) in self.gateways.iter_mut().zip(lines) {
            gateway.send(line.as_bytes());
        }
        self.gateways.each_ref().map(GatewayProcess::answer_line)
    }
}

/// Two laid stores of one kind, with the records of store B, whose keys the questions name.
struct Pair {
    kind: Kind,
    a: Scene,
    b: Scene,
    laid: Laid,
}

/// The arguments that set the scan bound, none for the default.
fn bounded(bound: Option<usize>) -> Vec<String> {
    bound.map_or_else(Vec::new, |rows| {
        vec!["--scan-bound".to_owned(), rows.to_string()]
    })
}

/// The members of the caller's Bind of `version` over `sources`.
fn bind(version: u32, sources: &[&str], operations: &[&str]) -> Value {
    let versions: Vec<u32> = (1..=version).collect();
    json!({"request_id": "b-1", "versions": versions, "workspace": WORKSPACE, "principal": CALLER,
        "host_session": "s-1", "sources": sources, "operations": operations})
}

/// Binds a gateway of `version` with the scan bound `bound` on each store and asks both every Find and Read.
fn ask_gateways(pair: &Pair, version: u32, bound: Option<usize>) -> Tally {
    let mut asked = Asked::start(pair, &bounded(bound));
    let mut sources = vec!["memory", "host_records"];
    if pair.kind.lists_alias(version) {
        sources.push(ALIAS);
    }
    let operations: &[&str] = match version {
        1 => &["find", "read"],
        _ => &["find", "read", "reach", "end"],
    };
    let line = json!({"bind": bind(version, &sources, operations)}).to_string();
    let answers = asked.answers([line.clone(), line.clone()]);
    let [(a, handle_a), (b, handle_b)] = answers.map(|answer| unhandled(&answer));
    asked.tally.compare(&line, &[a, b]);
    let mut ask = |operation: &str, mut body: Value| {
        let lines = [&handle_a, &handle_b].map(|handle| {
            body["handle"] = json!(handle);
            json!({operation: body}).to_string()
        });
        let question = lines[0].clone();
        let answers = asked.answers(lines);
        asked.tally.compare(&question, &answers);
        answers
    };
    if pair.kind == Kind::EndedGrant && version == 2 {
        let sources = json!([{"source": ALIAS, "workspace": TEAM}]);
        let reach = json!({"request_id": "h-1", "sources": sources});
        let end = json!({"request_id": "h-2", "source": ALIAS});
        for (operation, body, outcome) in [("reach", reach, "reached"), ("end", end, "ended")] {
            let [answer, _] = ask(operation, body);
            let answer: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
            assert_eq!(answer["outcome"], outcome, "{answer}");
        }
    }
    let mut source_sets = vec![vec!["memory"], vec!["memory", "host_records"]];
    let mut read_sources = vec!["memory"];
    if pair.kind.uses_alias() {
        source_sets.extend([vec!["memory", ALIAS], vec![ALIAS]]);
        read_sources.push(ALIAS);
    }
    for body in finds(&source_sets) {
        ask("find", body);
    }
    for body in reads(&pair.laid, &read_sources) {
        ask("read", body);
    }
    asked.tally
}

/// Launches the tool mode of `version` with the scan bound `bound` on each store and calls both of its tools on both.
fn ask_tools(pair: &Pair, version: u32, bound: Option<usize>) -> Tally {
    let mut sources = vec!["memory"];
    if pair.kind.lists_alias(version) {
        sources.push(ALIAS);
    }
    let launch = bind(version, &sources, &["find", "read"]).to_string();
    let args = [vec!["--tools".to_owned(), launch], bounded(bound)].concat();
    let mut asked = Asked::start(pair, &args);
    let mut call = |method: &str, params: Value| {
        let id = asked.tally.asked + 1;
        let line =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        let answers = asked.answers([line.clone(), line.clone()]);
        asked.tally.compare(&line, &answers);
    };
    let client = json!({"name": "hidden-pairs", "version": "0"});
    call(
        "initialize",
        json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": client}),
    );
    call("tools/list", json!({}));
    let mut source_sets = vec![vec!["memory"]];
    let mut read_sources = vec!["memory"];
    if pair.kind.uses_alias() {
        source_sets.push(vec!["memory", ALIAS]);
        read_sources.push(ALIAS);
    }
    let mut tool = |name: &str, body: &Value, members: [&str; 3]| {
        let arguments: Value = (members.into_iter())
            .map(|member| (member.to_owned(), body[member].clone()))
            .collect();
        call("tools/call", json!({"name": name, "arguments": arguments}));
    };
    for body in finds(&source_sets) {
        tool("memory_find", &body, ["query", "sources", "limit"]);
    }
    for body in reads(&pair.laid, &read_sources) {
        tool("memory_read", &body, ["source", "key", "revision"]);
    }
    asked.tally
}

/// Asks both stores of a pair of `kind` every question of every road, and returns each road's name and tally. Store A
/// serves memories on every road, and none on any where memory is off.
async fn roads(kind: Kind) -> Vec<(String, Tally)> {
    let (a, _) = lay(kind, false).await;
    let (b, laid) = lay(kind, true).await;
    let pair = Pair { kind, a, b, laid };
    let named = |road: &str, version: u32, bound: Option<usize>| {
        let bound = bound.map_or_else(|| "default".to_owned(), |rows| rows.to_string());
        format!("{kind:?}, {road} v{version}, scan bound {bound}")
    };
    let mut roads = Vec::new();
    for version in [1, 2] {
        for bound in BOUNDS {
            let tally = ask_gateways(&pair, version, bound);
            roads.push((named("gateway", version, bound), tally));
        }
        for bound in TOOL_BOUNDS {
            let tally = ask_tools(&pair, version, bound);
            roads.push((named("tool mode", version, bound), tally));
        }
    }
    let (mut asked, mut differed) = (0, 0);
    for (road, tally) in &roads {
        assert_eq!(
            tally.served == 0,
            kind == Kind::MemoryOff,
            "{road}: {} Reads served a memory; {:?}",
            tally.served,
            tally.first
        );
        asked += tally.asked;
        differed += tally.differed;
    }
    println!("{kind:?}: {asked} questions, {differed} differing");
    roads
}

/// Fails where an answer differs between the two stores of a pair of `kind`.
async fn assert_alike(kind: Kind) {
    let differing = roads(kind).await.into_iter().filter_map(|(road, tally)| {
        let first = tally.first?;
        Some(format!(
            "{road}: {} of {} answers differ, the first to {first}",
            tally.differed, tally.asked
        ))
    });
    let differing: Vec<String> = differing.collect();
    assert!(differing.is_empty(), "{}", differing.join("\n"));
}

/// One test a kind, which holds its two stores to equal answers.
macro_rules! alike {
    ($($name:ident: $kind:ident,)*) => {
        $(
            #[tokio::test]
            async fn $name() {
                assert_alike(Kind::$kind).await;
            }
        )*
    };
}

alike! {
    equal_stores_answer_alike: Equal,
    records_behind_memory_turned_off_shape_no_answer: MemoryOff,
    records_of_another_workspace_shape_no_answer: OtherWorkspace,
    another_principals_own_records_shape_no_answer: OtherPrincipalOwn,
    retired_records_shape_no_answer: Retired,
    rejected_records_shape_no_answer: Rejected,
    contradicted_records_shape_no_answer: Contradicted,
    quarantined_records_shape_no_answer: Quarantined,
    erased_records_shape_no_answer: Erased,
    a_corrected_records_earlier_text_shapes_no_answer: EarlierText,
    records_of_secret_sensitivity_shape_no_answer: SecretSensitivity,
    records_of_an_unlisted_source_shape_no_answer: UnlistedSource,
    records_of_an_alias_that_was_never_mapped_shape_no_answer: UnreachedAlias,
    records_of_an_alias_that_was_ended_shape_no_answer: EndedGrant,
}

/// The control of the comparison: on every road, further records that the caller may see change the answers to more
/// questions than to the Reads of their own keys, so to Finds too.
#[tokio::test]
async fn further_visible_records_change_an_answer() {
    let roads = roads(Kind::VisibleExtra).await;
    for (road, tally) in roads {
        assert!(
            tally.differed > HIDDEN,
            "{road}: {} answers differ",
            tally.differed
        );
    }
}

/// Two Binds' answers that differ in their handles alone compare as equal. A difference anywhere else counts: in another
/// member, in a member that repeats the handle, in a further member, in the order of the members, or in a space.
#[test]
fn an_answer_that_differs_outside_a_binds_handle_is_counted() {
    let differs = |b: &str| {
        let a = r#"{"request_id":"b-1","version":2,"handle":"h-1","scope":{"workspace":"ws","note":"h-1"}}"#;
        let mut tally = Tally::default();
        tally.compare("a Bind", &[a, b].map(|answer| unhandled(answer).0));
        tally.differed
    };
    let equal = r#"{"request_id":"b-1","version":2,"handle":"h-2","scope":{"workspace":"ws","note":"h-1"}}"#;
    assert_eq!(differs(equal), 0);
    for other in [
        r#"{"request_id":"b-1","version":1,"handle":"h-2","scope":{"workspace":"ws","note":"h-1"}}"#,
        r#"{"request_id":"b-1","version":2,"handle":"h-2","scope":{"workspace":"ws","note":"h-2"}}"#,
        r#"{"request_id":"b-1","version":2,"handle":"h-2","scope":{"workspace":"ws","note":"h-1","hidden":1}}"#,
        r#"{"version":2,"request_id":"b-1","handle":"h-2","scope":{"workspace":"ws","note":"h-1"}}"#,
        r#"{"request_id":"b-1","version":2,"handle":"h-2","scope":{"workspace":"ws", "note":"h-1"}}"#,
    ] {
        assert_eq!(differs(other), 1, "{other}");
    }
}

/// A question that store A refuses fails the comparison though both stores answer it alike: a refusal of the plain
/// gateway, one in a tool call's result, and an error of the tool server. A record whose text spells a refusal and a
/// served outcome is neither, and counts as the answer that it stands in.
#[test]
fn an_equal_refusal_fails_and_a_records_text_is_none() {
    let called = |mut answer: Value| {
        answer["next_steps"] = json!([]);
        let text = answer.to_string();
        json!({"jsonrpc": "2.0", "id": 1, "result": {"content": [{"type": "text", "text": text}]}})
    };
    let compared = |reply: Value| {
        let line = reply.to_string();
        std::panic::catch_unwind(|| {
            let mut tally = Tally::default();
            tally.compare("a question", &[line.clone(), line.clone()]);
            (tally.served, tally.differed)
        })
    };
    let refusal = json!({"request_id": "r-1", "refusal": "malformed_request"});
    for refused in [
        refusal.clone(),
        called(refusal),
        called(json!({"request_id": "r-1", "refusal": null})),
        json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32600, "message": "no"}}),
    ] {
        let failed = compared(refused.clone()).expect_err("a refusal is no equal answer");
        let why = failed.downcast::<String>().expect("the guard's words");
        assert!(why.contains("a question"), "{refused}: {why}");
    }
    let spells = r#"{"refusal":"denied","error":1,"outcome":"content"}"#;
    let found = json!({"request_id": "r-1", "results": [{"key": spells}], "sources": []});
    let read = json!({"request_id": "r-1", "outcome": "content", "content": {"summary": spells}});
    for (answer, served) in [(found, 0), (read, 1)] {
        for reply in [answer.clone(), called(answer)] {
            assert_eq!(compared(reply.clone()).ok(), Some((served, 0)), "{reply}");
        }
    }
}
