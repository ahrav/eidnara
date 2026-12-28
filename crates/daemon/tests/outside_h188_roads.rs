//! The outside seat h188 (explore, fields): the owner's isolation cases, each by road, at the default branch's tip.
//!
//! This file is no part of the product and lands nowhere: it stands on the seat's own branch
//! `eid-outside/eid-1/outside-h188-fields`. It reuses the site of `portable_isolation` (a daemon under a data root of
//! its own, the test's client, gateway processes) and adds the roads the registry's set does not vary: one probe a
//! case through a gateway bound under version 1, under version 2, the gateway's tool mode, and a plugin's route with
//! the harness `pi` and with the harness `opencode`, as a plugin opens one. A plugin's route is driven by the test's
//! own client, as the registry's set drives it: what the plugin's own process adds (which root it resolves, which
//! session id it sends) is outside this file.
//!
//! Each probe prints one line, `H188`, the case, the probe, the road, the cell and its detail, with a tab between,
//! and appends it to the file that `H188_OUT` names. A probe asserts nothing of the answer it records, so a run on
//! another build prints that build's cells.
//!
//! Run: `H188_OUT=/path/rows.tsv cargo nextest run --profile ci -p daemon --all-features --locked \
//!        --test outside_h188_roads -E 'test(/^h188_/)' --success-output final`

#![cfg(unix)]
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports)]

mod support;

#[path = "portable_isolation/cited.rs"]
mod cited;
#[path = "portable_isolation/harness.rs"]
mod harness;

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::{
    commit_request, read_request, route_identity, route_request, sha256_hex,
};
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use portable_gateway::{GatewayConfig, SeedError, SeedMemory, SeedStatement, Written, seed};
use serde_json::{Value, json};

use harness::{KERNEL_STORE, MEMORY_STORE, Site, Who};
use support::direct_host::{Launch, try_request_json};
use support::gateway_process::{
    GatewayProcess as Process, ended as run, erase_command, find, private_dir, read,
};

const READS: &str = "one reads the other's";
const CHANGES: &str = "one changes or ends the other's";
const LEARNS: &str = "one learns that the other's exists";
const SEPARATED: &str = "separated";
const NO_ROAD: &str = "not reachable by this road";

/// Prints one cell and appends it to the file that `H188_OUT` names.
fn row(case: &str, probe: &str, road: &str, cell: &str, detail: &str) {
    let detail = detail.replace(['\n', '\t'], " ");
    let line = format!("H188\t{case}\t{probe}\t{road}\t{cell}\t{detail}");
    println!("{line}");
    if let Some(out) = std::env::var_os("H188_OUT") {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out);
        // One write a row: the tests of a run append to the one file from a process each.
        let written = file
            .expect("the rows' file opens")
            .write_all(format!("{line}\n").as_bytes());
        written.expect("a row is written");
    }
}

/// A road of the gateway.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Road {
    V1,
    V2,
    Tools,
}

const ROADS: [Road; 3] = [Road::V1, Road::V2, Road::Tools];

impl Road {
    fn name(self) -> &'static str {
        match self {
            Self::V1 => "gateway, version 1",
            Self::V2 => "gateway, version 2",
            Self::Tools => "gateway, tool mode",
        }
    }
}

/// Bind's request for `who` as `road` sends it: version 2 offers both versions and lists `reach` and `end`.
fn bind_object(who: &Who, road: Road) -> Value {
    let mut bind = serde_json::to_value(who.request("b-1")).expect("a Bind encodes");
    if road == Road::V2 {
        bind["versions"] = json!([1, 2]);
        let mut operations = bind["operations"].as_array().expect("operations").clone();
        for word in ["reach", "end"] {
            if !operations.contains(&json!(word)) {
                operations.push(json!(word));
            }
        }
        bind["operations"] = json!(operations);
    }
    bind
}
struct Reader {
    road: Road,
    process: Process,
    handle: String,
    version: u64,
    calls: u64,
}

/// One gateway process bound as `who` on a road: a line gateway that was sent a Bind, or a tool server whose launch
/// holds the Bind and that was sent the protocol's first two messages.
impl Reader {
    /// The refusal's answer where the Bind is refused.
    async fn bind(site: &Site, held: u64, road: Road, who: &Who) -> Result<Self, String> {
        site.settled(held).await;
        Self::bind_at(site.data_root(), road, who)
    }

    /// The same under the data root `root`, whatever connections its daemon holds.
    fn bind_at(root: &Path, road: Road, who: &Who) -> Result<Self, String> {
        let bind = bind_object(who, road);
        if road == Road::Tools {
            let launch = bind.to_string();
            let mut process = Process::start(root, &["--tools", &launch]);
            let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "h188", "version": "1"}});
            let first = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer});
            process.send(first.to_string().as_bytes());
            let second = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
            process.send(second.to_string().as_bytes());
            let reply = process.answer();
            assert!(reply["error"].is_null(), "{reply}");
            return Ok(Self {
                road,
                process,
                handle: String::new(),
                version: 1,
                calls: 1,
            });
        }
        let mut process = Process::start(root, &[]);
        let answer = process.exchange(&json!({"bind": bind}));
        if answer.get("refusal").is_some() {
            let _ = process.finish();
            return Err(answer.to_string());
        }
        let handle = answer["handle"].as_str().expect("a handle").to_owned();
        let version = answer["version"].as_u64().expect("a version");
        assert_eq!(version, if road == Road::V2 { 2 } else { 1 }, "{answer}");
        Ok(Self {
            road,
            process,
            handle,
            version,
            calls: 0,
        })
    }

    /// The contract's answer to one call of a tool.
    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.calls += 1;
        let params = json!({"name": tool, "arguments": arguments});
        let line =
            json!({"jsonrpc": "2.0", "id": self.calls, "method": "tools/call", "params": params});
        self.process.send(line.to_string().as_bytes());
        let mut reply = self.process.answer();
        if !reply["error"].is_null() {
            return json!({"h188_protocol_error": reply["error"]});
        }
        reply["result"]["structuredContent"].take()
    }

    /// The answer to one Find of `query` over `memory`.
    fn find(&mut self, query: &str) -> Value {
        if self.road == Road::Tools {
            let arguments = json!({"query": query, "sources": ["memory"], "limit": 8});
            return self.call("memory_find", arguments);
        }
        self.calls += 1;
        let id = format!("f-{}", self.calls);
        self.process.exchange(&find(&id, &self.handle, query))
    }

    /// The answer to one Read of `key` at `revision` under `memory`.
    fn read(&mut self, key: &str, revision: u64) -> Value {
        if self.road == Road::Tools {
            let arguments = json!({"source": "memory", "key": key, "revision": revision});
            return self.call("memory_read", arguments);
        }
        self.calls += 1;
        let id = format!("r-{}", self.calls);
        self.process
            .exchange(&read(&id, &self.handle, key, revision))
    }

    /// Ends the process by closing its input; its status.
    fn close(self) -> i32 {
        self.process.finish().0
    }
}

/// The keys of a Find's results.
fn keys_of(answer: &Value) -> Vec<String> {
    let results = answer["results"].as_array().cloned().unwrap_or_default();
    let keys = results.iter().filter_map(|result| result["key"].as_str());
    keys.map(str::to_owned).collect()
}

/// The outcome or the refusal of an answer.
fn word_of(answer: &Value) -> String {
    let word = answer["outcome"].as_str().or(answer["refusal"].as_str());
    word.map_or_else(|| answer.to_string(), str::to_owned)
}

/// What the binding `who` on `road` is given of another's record `theirs`, whose text is `text`, by a Find of `query`
/// and a Read of its key: the cell and its detail.
async fn observe(
    site: &Site,
    held: u64,
    road: Road,
    who: &Who,
    query: &str,
    theirs: &Written,
    text: &str,
) -> (&'static str, String) {
    site.settled(held).await;
    observe_at(site.data_root(), road, who, query, theirs, text)
}

/// [`observe`] under the data root `root`.
fn observe_at(
    root: &Path,
    road: Road,
    who: &Who,
    query: &str,
    theirs: &Written,
    text: &str,
) -> (&'static str, String) {
    let mut reader = match Reader::bind_at(root, road, who) {
        Ok(reader) => reader,
        Err(refused) => return (SEPARATED, format!("Bind refused: {refused}")),
    };
    let found = reader.find(query);
    let results = found["results"].as_array().cloned().unwrap_or_default();
    // A result counts as the other's where its Read answers the other's text: under two data roots one key can name
    // two records.
    let mut hit = 0;
    for result in &results {
        let key = result["key"].as_str().unwrap_or("");
        let read = reader.read(key, result["revision"].as_u64().unwrap_or(0));
        hit += usize::from(read["content"]["summary"] == text);
    }
    let answer = reader.read(&theirs.object_id, theirs.revision);
    let holds = answer["content"]["summary"] == text;
    let status = reader.close();
    let detail = format!(
        "Find `{query}`: {hit} of {} result(s) read as the other's text, sources {}; Read of the other's key: `{}`{}; \
         the process ended {status}",
        results.len(),
        found["sources"],
        word_of(&answer),
        if holds {
            ", and `content.summary` is the other's text"
        } else {
            ", and no text of the other's"
        },
    );
    (if hit > 0 || holds { READS } else { SEPARATED }, detail)
}

struct Session<'a> {
    client: &'a Client,
    project: PathBuf,
    harness: &'static str,
    id: String,
    route: ClientRoute,
}

/// One session of a plugin: a route of the test's client at a project's root, with the plugin's harness name, the
/// harness's session id and, where given, the principal that the route names.
impl<'a> Session<'a> {
    async fn open(
        client: &'a Client,
        project: &Path,
        harness: &'static str,
        id: &str,
        principal: Option<&str>,
    ) -> Self {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(project, harness, id);
        identity.principal = principal.map(str::to_owned);
        let route = client
            .open_route(target, identity)
            .await
            .expect("route opens");
        Self {
            client,
            project: project.to_path_buf(),
            harness,
            id: id.to_owned(),
            route,
        }
    }

    /// The daemon's answer, or the error it answered as text under `h188_error`.
    async fn send(&self, body: Value) -> Value {
        match try_request_json(self.client, self.route, body).await {
            Ok(answer) => answer,
            Err(error) => json!({"h188_error": format!("{error:?}")}),
        }
    }

    /// A commit of one memory under `object_id` with the operation key `key`, as a plugin's memory tool writes one.
    async fn put(&self, key: &str, object_id: &str, summary: &str, principal_only: bool) -> Value {
        let mut spec = json!({
            "decision_id": format!("dec-{object_id}"),
            "object_id": object_id,
            "domain_id": "memory",
            "decision_kind": "DECISION",
            "payload": {"summary": summary, "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        });
        if principal_only {
            spec["principal_only"] = json!(true);
        }
        let operations = vec![json!({"op": "insert_decision", "spec": spec})];
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(&self.project, &self.id, key, operations, vec![]);
        request["intent"]["actor"] = json!(format!("agent:{}", self.harness));
        request["intent"]["request_digest"] = json!(digest);
        self.send(request).await
    }

    /// The memories the route is served on the explicit-search surface: each one's object id and summary.
    async fn rows(&self) -> Vec<(String, String)> {
        let request = read_request(&self.project, &self.id, "explicit_search", None);
        let read = self.send(request).await;
        let rows = read["rows"].as_array().cloned().unwrap_or_default();
        let text = |value: &Value| value.as_str().unwrap_or("").to_owned();
        (rows.iter())
            .filter(|row| row["object"]["object_kind"] == "decision")
            .map(|row| {
                (
                    text(&row["object"]["object_id"]),
                    text(&row["decision"]["payload"]["summary"]),
                )
            })
            .collect()
    }

    /// How many of the route's memories hold `needle` in their summary.
    async fn holding(&self, needle: &str) -> usize {
        let rows = self.rows().await;
        rows.iter()
            .filter(|(_, summary)| summary.contains(needle))
            .count()
    }

    /// Whether the route is served the memory `object_id`.
    async fn has(&self, object_id: &str) -> usize {
        let rows = self.rows().await;
        rows.iter().filter(|(id, _)| id == object_id).count()
    }

    /// The answer to a pass of one user message `text` under the message id `mid`.
    async fn pass(&self, mid: &str, text: &str) -> Value {
        let content = json!([{"kind": {"type": "text", "text": text}}]);
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": "owned-llmrunner",
            "session_id": self.id,
            "render_config": "config-1",
            "messages": [{"mid": mid, "ck": {"role": "user", "content": content}}],
        });
        self.send(request).await
    }

    /// `text` as the message this session's user typed, offered to capture.
    async fn typed(&self, mid: &str, text: &str) -> Value {
        let mut capture = route_request("memory.capture", &self.id, &self.project);
        capture["messages"] = json!([{"id": mid, "role": "user", "text": text}]);
        self.send(capture).await
    }

    /// The capture work the daemon hands this route for a model call.
    async fn next(&self) -> Value {
        self.send(route_request(
            "memory.capture.next",
            &self.id,
            &self.project,
        ))
        .await
    }

    /// Submits for `work` an extraction that stores `content` as a rule quoted from `quote`.
    async fn submit(&self, work: &Value, content: &str, quote: &str) -> Value {
        let prompt: Value =
            serde_json::from_str(work["prompt"].as_str().unwrap_or("null")).unwrap_or_default();
        let message_id = prompt["messages"][0]["id"].clone();
        let memory = json!({"category": "PROJECT_RULES", "content": content, "quote": quote,
            "speaker": "user", "lifetime": "lasting"});
        let decisions = json!([{"message_id": message_id, "memories": [memory]}]);
        let extraction = json!({"version": 1, "decisions": decisions});
        let mut submit = route_request("memory.capture.submit", &self.id, &self.project);
        submit["lease"] = work["lease"].clone();
        submit["model"] = work["model"].clone();
        submit["output"] = json!(extraction.to_string());
        self.send(submit).await
    }

    async fn status(&self) -> Value {
        let status = json!({"method": "session.status", "session_id": self.id,
            "include_history_segments_after_seq": -1});
        self.send(status).await
    }

    async fn delete(&self) -> Value {
        self.send(json!({"method": "session.delete", "session_id": self.id}))
            .await
    }

    async fn close(self) {
        self.client
            .close_route(self.route)
            .await
            .expect("route closes");
    }
}

/// How many strings of `value` hold `needle`, the names of its members among them.
fn strings_holding(value: &Value, needle: &str) -> usize {
    match value {
        Value::String(text) => usize::from(text.contains(needle)),
        Value::Array(items) => items.iter().map(|item| strings_holding(item, needle)).sum(),
        Value::Object(members) => (members.iter())
            .map(|(name, member)| {
                usize::from(name.contains(needle)) + strings_holding(member, needle)
            })
            .sum(),
        _ => 0,
    }
}

/// A short form of an answer for a row's detail.
fn brief(answer: &Value) -> String {
    let text = answer.to_string();
    if text.len() <= 260 {
        text
    } else {
        format!("{}...", &text[..text.floor_char_boundary(260)])
    }
}

/// Names a model in the site's user tier: capture issues no lease without one, and nothing a probe sends calls it.
fn name_a_model(site: &Site) {
    let tier = site.config_home.join("eidnara");
    std::fs::create_dir(&tier).expect("the user tier's directory");
    let config = json!({"history_summarizer": {"model": "test/model"}});
    std::fs::write(tier.join("eidnara.jsonc"), config.to_string()).expect("the user tier");
}

const PLUGINS: [&str; 2] = ["pi", "opencode"];

fn plugin_road(harness: &str) -> String {
    format!("{harness}'s plugin (its route)")
}

const CASE1: &str = "1 two users";

/// Case 1: alice and bob, two principals of one workspace and two sessions of one project, under one data root.
#[tokio::test]
async fn h188_case1_two_users() {
    let site = Site::start().await;
    name_a_model(&site);
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let text = "alice keeps the falcon ledger in the blue vault";
    let note = site.write(&alice, "ledger", text).await;
    let probe = "bob, bound to alice's workspace under his own principal, looks for alice's note and reads its key";
    for road in ROADS {
        let (cell, detail) = observe(&site, 1, road, &bob, "falcon ledger", &note, text).await;
        row(CASE1, probe, road.name(), cell, &detail);
    }
    let project = site.project("acme-app");
    for harness in PLUGINS {
        let road = plugin_road(harness);
        let id = format!("mem-{harness}-ledger");
        let hers = Session::open(&site.client, &project, harness, "alice-1", None).await;
        let put = hers.put(&id, &id, text, false).await;
        let his = Session::open(&site.client, &project, harness, "bob-1", None).await;
        let hit = his.has(&id).await;
        let detail = format!(
            "alice's memory tool commits {}; bob's session of the project is served {hit} of her rows on the \
             explicit-search surface, in `decision.payload.summary`",
            put["state"]
        );
        let probe = "bob's session of the project reads the memory alice's session wrote with the memory tool";
        row(
            CASE1,
            probe,
            &road,
            if hit > 0 { READS } else { SEPARATED },
            &detail,
        );

        // A rule alice typed, captured, and bob's next pass.
        let rule = format!("Address my {harness} hand-off notes to Alice in French.");
        let typed = hers.typed("typed-1", &rule).await;
        let work = hers.next().await;
        let stored = hers
            .submit(
                &work,
                "Alice's hand-off notes are in French and addressed to her.",
                &rule,
            )
            .await;
        let delivered = his.pass("m-1", "Please tidy the README headings.").await;
        let held = strings_holding(&delivered, &rule);
        let detail = format!(
            "capture answers `{}`, the work `{}`, the submit `{}`; bob's pass answers `{}` with {held} string(s) \
             that hold alice's typed sentence",
            word_state(&typed),
            word_state(&work),
            word_state(&stored),
            delivered["status"]
        );
        let probe = "alice types a rule for her own notes; bob's session of the project sends its next pass";
        row(
            CASE1,
            probe,
            &road,
            if held > 0 { READS } else { SEPARATED },
            &detail,
        );

        // A record that alice alone reads: a route that names her writes it.
        let private = format!("mem-{harness}-private");
        let secret = "alice alone reads the heron ledger";
        let named = Session::open(&site.client, &project, harness, "alice-2", Some("alice")).await;
        let put = named.put(&private, &private, secret, true).await;
        let own = named.has(&private).await;
        let bobs = Session::open(&site.client, &project, harness, "bob-2", Some("bob")).await;
        let (seen, unnamed) = (bobs.has(&private).await, his.has(&private).await);
        let taken = bobs
            .put(
                &private,
                &private,
                "bob writes under the same object id",
                true,
            )
            .await;
        let learns = taken["state"]["reason"] == "already_exists";
        let detail = format!(
            "alice's commit with `principal_only` answers {}; served to alice's route {own}, to a route that names \
             bob {seen}, to a route that names nobody {unnamed}; bob's commit of the same object id answers {}",
            put["state"], taken["state"]
        );
        let cell = if seen + unnamed > 0 {
            READS
        } else if learns {
            LEARNS
        } else {
            SEPARATED
        };
        let probe = "a record alice alone reads, read by a route that names bob and one that names nobody; bob then \
                     commits its object id";
        row(CASE1, probe, &road, cell, &detail);
        for session in [hers, his, named, bobs] {
            session.close().await;
        }
    }
    // Alice herself, through a gateway that maps the project, looks for the record she alone reads.
    let mapped = Who::new("acme/alice", "alice").mapped(&project);
    for road in ROADS {
        let mut reader = Reader::bind(&site, 1, road, &mapped)
            .await
            .expect("alice's mapped Bind");
        let found = keys_of(&reader.find("heron falcon ledger"));
        let count = |mark: &str| found.iter().filter(|key| key.ends_with(mark)).count();
        let (private, shared) = (count("-private"), count("-ledger"));
        let read = reader.read("mem-pi-private", 1);
        reader.close();
        let detail = format!(
            "alice's own mapped binding finds {private} of the 2 records she alone reads and {shared} of the \
             project's 2 that anyone reads; its Read of her own record's key answers `{}`",
            word_of(&read)
        );
        let probe = "alice, bound as `alice` to the project, looks for the records she alone reads";
        row(
            CASE1,
            probe,
            road.name(),
            if private == 0 { NO_ROAD } else { SEPARATED },
            &detail,
        );
    }
}

/// The state word of a capture answer.
fn word_state(answer: &Value) -> String {
    answer["state"]
        .as_str()
        .map_or_else(|| brief(answer), str::to_owned)
}

const CASE2: &str = "2 two overlapping teams";

/// Case 2: team x (alice, bob) and team y (bob, carol), a workspace each, under one data root.
#[tokio::test]
async fn h188_case2_two_overlapping_teams() {
    let site = Site::start().await;
    let (x_text, y_text) = (
        "team x ships the osprey build on monday",
        "team y ships the kestrel build on friday",
    );
    let x_note = site
        .write(&Who::new("team-x", "alice"), "plan", x_text)
        .await;
    let y_note = site
        .write(&Who::new("team-y", "carol"), "plan", y_text)
        .await;
    let alice = Who::new("team-x", "alice");
    for road in ROADS {
        let (cell, detail) =
            observe(&site, 1, road, &alice, "kestrel build", &y_note, y_text).await;
        let probe = "alice, of team x alone, looks for team y's note and reads its key";
        row(CASE2, probe, road.name(), cell, &detail);

        // Bob, of both teams, in one binding.
        let bob = Who::new("team-x", "bob").reaching(&["teamy"]);
        let mut bind = bob.request("b-1");
        if road != Road::V2 {
            bind.versions = vec![1];
        }
        site.settled(1).await;
        let detail = if road == Road::Tools {
            let launch = serde_json::to_string(&bind).unwrap();
            let mut reader = Reader {
                road,
                process: Process::start(site.data_root(), &["--tools", &launch]),
                handle: String::new(),
                version: 1,
                calls: 1,
            };
            let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "h188", "version": "1"}});
            let first = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer});
            reader.process.send(first.to_string().as_bytes());
            let _ = reader.process.answer();
            let both = reader.call(
                "memory_find",
                json!({"query": "build", "sources": ["memory", "teamy"], "limit": 8}),
            );
            let reach = reader.call(
                "reach",
                json!({"sources": [{"source": "teamy", "workspace": "team-y"}]}),
            );
            reader.close();
            format!(
                "a launch that lists the alias `teamy`: a Find over `memory` and `teamy` answers {}, and a call of \
                     a tool `reach` answers {}",
                brief(&both["sources"]),
                brief(&reach)
            )
        } else {
            let mut process = Process::start(site.data_root(), &[]);
            let bound = process.exchange(&json!({"bind": bind}));
            let handle = bound["handle"].as_str().unwrap_or("").to_owned();
            let entry = json!({"source": "teamy", "workspace": "team-y"});
            let reach =
                json!({"reach": {"request_id": "h-1", "handle": handle, "sources": [entry]}});
            let reached = process.exchange(&reach);
            let mut find = find("f-1", &handle, "build");
            find["find"]["sources"] = json!(["memory", "teamy"]);
            let found = process.exchange(&find);
            let _ = process.finish();
            format!(
                "bound at version {}; `reach` answers `{}`; one Find over `memory` and `teamy` answers {} \
                     result(s), sources {}",
                bound["version"],
                word_of(&reached),
                keys_of(&found).len(),
                found["sources"]
            )
        };
        let probe = "bob, of both teams, asks for both teams' memory in one binding";
        row(CASE2, probe, road.name(), "(a function, no cell)", &detail);
    }
    // A plugin's route names a project and no team: a team is a project of its own here.
    let (x_app, y_app) = (site.project("team-x-app"), site.project("team-y-app"));
    for harness in PLUGINS {
        let carol = Session::open(&site.client, &y_app, harness, "carol-1", None).await;
        let id = format!("mem-{harness}-plan");
        let put = carol.put(&id, &id, y_text, false).await;
        let alice = Session::open(&site.client, &x_app, harness, "alice-1", None).await;
        let hit = alice.has(&id).await;
        let taken = alice.put(&id, &id, x_text, false).await;
        let learns = taken["state"]["reason"] == "already_exists";
        let detail = format!(
            "carol's commit in team y's project answers {}; alice's session of team x's project is served {hit} of \
             its rows; alice's commit of the same object id in her own project answers {}",
            put["state"], taken["state"]
        );
        let cell = if hit > 0 {
            READS
        } else if learns {
            LEARNS
        } else {
            SEPARATED
        };
        let probe = "alice's session of team x's project reads team y's project, then names a memory as team y did";
        row(CASE2, probe, &plugin_road(harness), cell, &detail);
        carol.close().await;
        alice.close().await;
    }
    let _ = x_note;
}

const CASE3: &str = "3 two organizations";

/// Case 3: acme and globex under one data root, a workspace and a project each.
#[tokio::test]
async fn h188_case3_two_organizations() {
    let site = Site::start().await;
    let (a_text, g_text) = (
        "acme sells the falcon unit at ninety",
        "globex sells the heron unit at forty",
    );
    let a_note = site.write(&Who::new("acme", "ann"), "price", a_text).await;
    let _ = site
        .write(&Who::new("globex", "gil"), "price", g_text)
        .await;
    for road in ROADS {
        let globex = Who::new("globex", "gil");
        let (cell, detail) = observe(&site, 1, road, &globex, "falcon unit", &a_note, a_text).await;
        let probe = "globex, bound to its own workspace, looks for acme's note and reads its key";
        row(CASE3, probe, road.name(), cell, &detail);
    }
    let (a_app, g_app) = (site.project("acme-app"), site.project("globex-app"));
    for harness in PLUGINS {
        let ann = Session::open(&site.client, &a_app, harness, "ann-1", None).await;
        let id = format!("mem-{harness}-price");
        let key = format!("op-{harness}-price");
        let put = ann.put(&key, &id, a_text, false).await;
        let gil = Session::open(&site.client, &g_app, harness, "gil-1", None).await;
        let hit = gil.has(&id).await;
        // The same operation key and another object id; then the object id acme's memory holds.
        let other = format!("mem-{harness}-price-g");
        let keyed = gil.put(&key, &other, g_text, false).await;
        let taken = gil.put(&format!("{key}-2"), &id, g_text, false).await;
        let learns = taken["state"]["reason"] == "already_exists";
        let detail = format!(
            "acme's commit answers {}; globex's session of its own project is served {hit} of acme's rows; its \
             commit under acme's operation key and an object id of its own answers {}; its commit of the object id \
             that acme's memory holds answers {}",
            put["state"], keyed["state"], taken["state"]
        );
        let cell = if hit > 0 {
            READS
        } else if learns {
            LEARNS
        } else {
            SEPARATED
        };
        let probe = "globex's session of its own project reads acme's project, writes under acme's operation key, \
                     then under acme's object id";
        row(CASE3, probe, &plugin_road(harness), cell, &detail);
        ann.close().await;
        gil.close().await;
    }
}

const CASE4: &str = "4 a shared project";

/// Case 4: alice of acme and bob of globex share one project; alice states a preference for herself in a session.
#[tokio::test]
async fn h188_case4_a_shared_project() {
    let site = Site::start().await;
    let project = site.project("shared-app");
    let text = "alice prefers the falcon colour scheme for her own terminal";
    (site.plugin_put(&project, "mem-alice-preference", text)).await;
    let hers = Written {
        object_id: "mem-alice-preference".to_owned(),
        revision: 1,
    };
    let bob = Who::new("globex/bob", "bob").mapped(&project);
    for road in ROADS {
        let (cell, detail) = observe(&site, 1, road, &bob, "falcon colour", &hers, text).await;
        let probe = "bob, who maps the shared project, looks for the preference alice stated for herself there";
        row(CASE4, probe, road.name(), cell, &detail);
    }
    for harness in PLUGINS {
        let his = Session::open(&site.client, &project, harness, "bob-1", None).await;
        let hit = his.holding("falcon colour").await;
        let detail = format!(
            "bob's session of the project is served {hit} row(s) that hold alice's preference"
        );
        let probe = "bob's session of the shared project reads the preference alice stated for herself there";
        row(
            CASE4,
            probe,
            &plugin_road(harness),
            if hit > 0 { READS } else { SEPARATED },
            &detail,
        );
        his.close().await;
    }
}

const CASE5: &str = "5 a revoked membership";

/// Case 5: bob is bound to team x, and the team's host revokes him; then the team erases a note while his gateway
/// still runs.
#[tokio::test]
async fn h188_case5_a_revoked_membership() {
    let site = Site::start().await;
    let text = "team x meets the osprey customer on tuesday";
    let note = site
        .write(&Who::new("team-x", "alice"), "meeting", text)
        .await;
    let bob = Who::new("team-x", "bob");
    for road in ROADS {
        let mut reader = Reader::bind(&site, 1, road, &bob).await.expect("bob binds");
        let before = keys_of(&reader.find("osprey customer")).len();
        let end = match road {
            Road::Tools => reader.call("end", json!({})),
            _ => {
                let end = json!({"end": {"request_id": "e-1", "handle": reader.handle}});
                reader.process.exchange(&end)
            }
        };
        let after = reader.find("osprey customer");
        let still = keys_of(&after).len();
        let read = reader.read(&note.object_id, note.revision);
        let holds = read["content"]["summary"] == text;
        let detail = format!(
            "bound at version {}; before: {before} row(s); the host's `end` answers {}; behind it a Find answers \
             {still} row(s) (`{}`) and a Read of the note's key `{}`{}",
            reader.version,
            brief(&end),
            word_of(&after),
            word_of(&read),
            if holds { " with the note's text" } else { "" }
        );
        let cell = if still > 0 || holds { READS } else { SEPARATED };
        let probe = "the host revokes bob by a line to his running gateway, and bob's gateway is asked again";
        row(CASE5, probe, road.name(), cell, &detail);
        reader.close();
    }
    // The team erases the note while a former member's gateway still runs, as where the host has no line to end it.
    for road in [Road::V1, Road::Tools] {
        let name = format!("meeting-{}", if road == Road::V1 { "v1" } else { "tools" });
        let note = site.write(&Who::new("team-x", "alice"), &name, text).await;
        let mut reader = Reader::bind(&site, 1, road, &bob).await.expect("bob binds");
        let first = reader.read(&note.object_id, note.revision);
        let args = [
            "--workspace",
            "team-x",
            "--key",
            &note.object_id,
            "--operator",
            "operator",
        ];
        let (status, stdout, _) = run(erase_command(site.data_root(), &args));
        let again = reader.read(&note.object_id, note.revision);
        let found = keys_of(&reader.find("osprey customer"));
        let hit = found.iter().filter(|key| **key == note.object_id).count();
        let holds = again["content"]["summary"] == text;
        let detail = format!(
            "bob's Read answers `{}`; the operator's erase ends {status} with {}; bob's gateway, still bound, then \
             reads the key as `{}` and finds {hit} row(s) of the erased note",
            word_of(&first),
            stdout.trim(),
            word_of(&again)
        );
        let cell = if hit > 0 || holds { READS } else { SEPARATED };
        let probe = "the team erases a note while the former member's gateway still runs; the gateway is asked again";
        row(CASE5, probe, road.name(), cell, &detail);
        reader.close();
    }
    for harness in PLUGINS {
        let probe = "the host revokes a member";
        let detail = "a plugin's route names a project, a harness and a session and no member: nothing a host \
                      could revoke; a route that names a principal carries a claim that the daemon does not check";
        row(CASE5, probe, &plugin_road(harness), NO_ROAD, detail);
    }
}

const CASE6: &str = "6 identical names";
const RULE: &str = "Ship the launch notes to the release channel before noon.";
const BUDGET: &str = "the falcon budget is nine thousand";

fn total(rows: &[(String, i64)]) -> i64 {
    rows.iter().map(|row| row.1).sum()
}

/// What a second route under the first's session id is given of the first's session, and what it does to it. The
/// first sends a pass that holds [`BUDGET`]; the second asks the session's status, sends a pass of a conversation of
/// its own, asks again and deletes the session; then the first's user types a rule. `rows` is the first's site: the
/// rows of its memory store that hold the session id are counted ahead of the second's calls and behind its delete.
async fn shared_session(
    first: &Session<'_>,
    second: &Session<'_>,
    rows: &Site,
) -> (&'static str, String) {
    let passed = first.pass("m-1", &format!("Remember that {BUDGET}.")).await;
    let before = rows.rows_holding(MEMORY_STORE, &first.id);
    let ahead = second.status().await;
    let theirs = second.pass("x-1", "Please tidy the README headings.").await;
    let then = second.status().await;
    let held = [&ahead, &theirs, &then].map(|answer| strings_holding(answer, BUDGET));
    let deleted = second.delete().await;
    let after = rows.rows_holding(MEMORY_STORE, &first.id);
    let typed = first
        .typed(
            "typed-5",
            "Keep the falcon budget out of the release notes.",
        )
        .await;
    let work = first.next().await;
    let detail = format!(
        "the first's pass answers `{}`, and its memory store then holds the session id in {before:?}; the second's \
         `session.status` ahead of a pass of its own answers {}; its pass answers `{}`; its `session.status` then \
         answers {}; {} string(s) of those three answers hold the first's text; its `session.delete` answers {}, and \
         the first's store then holds the session id in {after:?}; a rule that the first's user types behind that \
         delete is answered `{}`, and the first's `memory.capture.next` then `{}`",
        word_status(&passed),
        brief(&ahead),
        word_status(&theirs),
        brief(&then),
        held.iter().sum::<usize>(),
        brief(&deleted),
        word_state(&typed),
        word_state(&work)
    );
    let cell = if held.iter().sum::<usize>() > 0 {
        READS
    } else if total(&after) < total(&before) {
        CHANGES
    } else if ahead.to_string().contains("session_unresolved") {
        LEARNS
    } else {
        SEPARATED
    };
    (cell, detail)
}

/// The status word of a pass's answer.
fn word_status(answer: &Value) -> String {
    answer["status"]
        .as_str()
        .map_or_else(|| brief(answer), str::to_owned)
}

/// Whether the second route is handed the first's typed sentence as capture work. The first's own route then takes
/// the work and settles it, so that no lease is left.
async fn shared_capture(
    first: &Session<'_>,
    second: &Session<'_>,
    mid: &str,
) -> (&'static str, String) {
    let typed = "Keep the falcon budget out of the public notes.";
    let accepted = first.typed(mid, typed).await;
    let work = second.next().await;
    let held = strings_holding(&work, "falcon budget");
    let own = first.next().await;
    let settled = if own["state"] == "work" {
        word_state(
            &first
                .submit(
                    &own,
                    "The falcon budget stays out of the public notes.",
                    typed,
                )
                .await,
        )
    } else {
        "not sent".to_owned()
    };
    let detail = format!(
        "the first's `memory.capture` answers `{}`; the second's `memory.capture.next` answers `{}` with {held} \
         string(s) that hold the first's typed sentence; the first's own then answers `{}`, and its submit `{settled}`",
        word_state(&accepted),
        word_state(&work),
        word_state(&own)
    );
    (if held > 0 { READS } else { SEPARATED }, detail)
}

/// Case 6, the principal differs: both hosts choose the workspace `main`, the host session `s-1`, the name `launch`,
/// the project's path, the session id `s-1` and the rule's text; the deployment sets the principal.
#[tokio::test]
async fn h188_case6_the_principal_differs() {
    let site = Site::start().await;
    name_a_model(&site);
    let way = "the principal differs";
    let (acme, globex) = (
        Who::new("main", "acme-admin"),
        Who::new("main", "globex-admin"),
    );
    let first = site.write(&acme, "launch", RULE).await;
    let theirs_text = format!("acme notes that {BUDGET}");
    let budget = site.write(&acme, "budget", &theirs_text).await;
    let equal = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", RULE),
        writer: &globex.principal,
    };
    let second = site.state(&globex, &equal).await;
    let own = "globex notes that the heron budget is four thousand";
    let other = SeedStatement::Put {
        name: "budget",
        memory: SeedMemory::tool("DECISION", own),
        writer: &globex.principal,
    };
    let third = site.state(&globex, &other).await;
    let repeat = second
        .as_ref()
        .is_ok_and(|written| written.object_id == first.object_id);
    let detail = format!(
        "acme's writes answer the keys `{}` and `{}`; globex's write of the equal rule under the equal name answers \
         {second:?}; its write of a note of its own under the name of acme's other note answers {third:?}; the store \
         holds {} commit(s) of the seeding function",
        first.object_id,
        budget.object_id,
        site.seed_commits()
    );
    let cell = if repeat || third.is_err() {
        LEARNS
    } else {
        SEPARATED
    };
    let probe = format!(
        "{way}: globex writes the equal rule under the equal name, then a note of its own under acme's other name"
    );
    row(CASE6, &probe, "gateway, seeding function", cell, &detail);
    for road in ROADS {
        let (cell, detail) = observe(
            &site,
            1,
            road,
            &globex,
            "falcon budget",
            &budget,
            &theirs_text,
        )
        .await;
        let probe = format!(
            "{way}: globex's host sends acme's Bind with its own principal and looks for acme's note"
        );
        row(CASE6, &probe, road.name(), cell, &detail);
    }
    let project = site.project("app");
    for harness in PLUGINS {
        let road = plugin_road(harness);
        let session = format!("s-1-{harness}");
        let theirs = Session::open(
            &site.client,
            &project,
            harness,
            &session,
            Some("acme-admin"),
        )
        .await;
        let ours = Session::open(
            &site.client,
            &project,
            harness,
            &session,
            Some("globex-admin"),
        )
        .await;
        let (key, id) = (format!("launch-{harness}"), format!("mem-{harness}-launch"));
        let put = theirs.put(&key, &id, RULE, false).await;
        let (private_key, private) = (format!("budget-{harness}"), format!("mem-{harness}-budget"));
        let hidden = theirs
            .put(
                &private_key,
                &private,
                &format!("acme alone reads that {BUDGET}"),
                true,
            )
            .await;
        let (shared, seen) = (ours.has(&id).await, ours.has(&private).await);
        let same = ours.put(&key, &id, RULE, false).await;
        let taken = ours
            .put(
                &private_key,
                &private,
                "globex alone reads that the heron budget is four",
                true,
            )
            .await;
        let detail = format!(
            "acme's commit answers {}, and its commit with `principal_only` {}; the route that names globex's \
             principal is served {shared} row(s) of the rule and {seen} of the record acme alone reads; its equal \
             commit (key, object id, text) answers {}; its commit of the private record's key and object id answers {}",
            put["state"],
            hidden["state"],
            brief(&same),
            brief(&taken)
        );
        let cell = if shared + seen > 0 {
            READS
        } else if taken["state"]["reason"] == "already_exists" {
            LEARNS
        } else {
            SEPARATED
        };
        let probe = format!(
            "{way}: two routes at one project path that name the two principals; one object id and key"
        );
        row(CASE6, &probe, &road, cell, &detail);
        let (cell, detail) = shared_capture(&theirs, &ours, "typed-9").await;
        let probe =
            format!("{way}: acme's user types a rule; globex's route asks for capture work");
        row(CASE6, &probe, &road, cell, &detail);
        let (cell, detail) = shared_session(&theirs, &ours, &site).await;
        let probe = format!(
            "{way}: the two routes carry one session id; the second asks for the first's session"
        );
        row(CASE6, &probe, &road, cell, &detail);
        theirs.close().await;
        ours.close().await;
    }
}

fn shared_checkout(holder: &tempfile::TempDir) -> PathBuf {
    let project = std::fs::canonicalize(holder.path())
        .expect("the holder resolves")
        .join("app");
    std::fs::create_dir_all(project.join(".git")).expect("the checkout's .git entry");
    project
}

/// Case 6, the data root differs: both hosts send one Bind (`main`, `admin`, `s-1`), name one note `launch` with one
/// text, map one project path and carry one session id; each has a daemon under a data root of its own.
#[tokio::test]
async fn h188_case6_the_data_root_differs() {
    let (one, other) = (Site::start().await, Site::start().await);
    name_a_model(&one);
    name_a_model(&other);
    let way = "the data root differs";
    let admin = Who::new("main", "admin");
    let holder = private_dir();
    let project = shared_checkout(&holder);
    let theirs_text = format!("acme notes that {BUDGET}");
    let first = one.write(&admin, "launch", RULE).await;
    let budget = one.write(&admin, "budget", &theirs_text).await;
    let second = other.write(&admin, "launch", RULE).await;
    let ours = other
        .write(
            &admin,
            "budget",
            "globex notes that the heron budget is four thousand",
        )
        .await;
    for road in ROADS {
        let (cell, detail) = observe(
            &other,
            1,
            road,
            &admin,
            "falcon budget",
            &budget,
            &theirs_text,
        )
        .await;
        let detail = format!(
            "{detail}; the equal writes answer the keys `{}` and `{}`, the notes of different text `{}` and `{}`",
            first.object_id, second.object_id, budget.object_id, ours.object_id
        );
        let probe =
            format!("{way}: globex's host sends acme's Bind byte for byte under its own data root");
        row(CASE6, &probe, road.name(), cell, &detail);
    }
    for harness in PLUGINS {
        let road = plugin_road(harness);
        let session = format!("s-1-{harness}");
        let acme = Session::open(&one.client, &project, harness, &session, None).await;
        let globex = Session::open(&other.client, &project, harness, &session, None).await;
        let (key, id) = (format!("launch-{harness}"), format!("mem-{harness}-launch"));
        let put = acme.put(&key, &id, &theirs_text, false).await;
        let hit = globex.has(&id).await;
        let same = globex
            .put(
                &key,
                &id,
                "globex notes that the heron budget is four thousand",
                false,
            )
            .await;
        let detail = format!(
            "acme's commit answers {}; globex's route at the same path under its own data root is served {hit} of \
             acme's rows; its commit under the same operation key and object id answers {}",
            put["state"], same["state"]
        );
        let probe =
            format!("{way}: two routes at one project path, one object id and one operation key");
        row(
            CASE6,
            &probe,
            &road,
            if hit > 0 { READS } else { SEPARATED },
            &detail,
        );
        let (cell, detail) = shared_capture(&acme, &globex, "typed-9").await;
        let probe =
            format!("{way}: acme's user types a rule; globex's route asks for capture work");
        row(CASE6, &probe, &road, cell, &detail);
        let (cell, detail) = shared_session(&acme, &globex, &one).await;
        let probe = format!(
            "{way}: the two routes carry one session id; the second asks for the first's session"
        );
        row(CASE6, &probe, &road, cell, &detail);
        acme.close().await;
        globex.close().await;
    }
    let files = other.holding(&["falcon budget"]);
    let detail = format!("the files under globex's data root that hold acme's words: {files:?}");
    let probe = format!("{way}: every file under globex's data root is searched for acme's words");
    row(
        CASE6,
        &probe,
        "every road",
        if files == [Vec::<String>::new()] {
            SEPARATED
        } else {
            READS
        },
        &detail,
    );
}

/// A fixture daemon at `root` with the user tier under `config_home`, and a client of the test's own once its store
/// serves.
async fn daemon_at(
    root: &Path,
    config_home: &Path,
    project: &Path,
) -> (support::direct_host::FixtureProcess, Client) {
    let fixture = Launch::at(root.to_path_buf())
        .config_home(config_home)
        .start();
    let client = Client::connect(fixture.connection_file())
        .await
        .expect("the test's client connects");
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = client
        .open_route(target, route_identity(project, "opencode", "readiness"))
        .await;
    let route = route.expect("route opens");
    support::direct_host::wait_for_store(&client, route, "readiness").await;
    client.close_route(route).await.expect("route closes");
    (fixture, client)
}

/// Case 6, the daemon differs: one data root path, one Bind, one project path, one session id; acme's daemon runs
/// and ends, and globex's daemon, another process, starts under the same path, as where a volume or a runner's
/// home is handed from one tenant to the next.
#[tokio::test]
async fn h188_case6_the_daemon_differs() {
    let way = "the daemon differs";
    let (state, scratch, holder) = (private_dir(), private_dir(), private_dir());
    let root = std::fs::canonicalize(state.path()).expect("the data root resolves");
    let (config_home, home) = (
        scratch.path().join("config-home"),
        scratch.path().join("home"),
    );
    std::fs::create_dir_all(config_home.join("eidnara")).expect("the user tier");
    std::fs::create_dir(&home).expect("a home directory");
    let model = json!({"history_summarizer": {"model": "test/model"}});
    std::fs::write(config_home.join("eidnara/eidnara.jsonc"), model.to_string())
        .expect("the user tier");
    let project = shared_checkout(&holder);
    let admin = Who::new("main", "admin");
    let theirs_text = format!("acme notes that {BUDGET}");

    let (first, client) = daemon_at(&root, &config_home, &project).await;
    let first_pid = first.pid();
    let config = GatewayConfig::new(first.connection_file())
        .with_home(Some(home.clone()))
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
    let put = SeedStatement::Put {
        name: "budget",
        memory: SeedMemory::tool("DECISION", &theirs_text),
        writer: "admin",
    };
    let budget = seed(&config, &admin.request("seed"), &put)
        .await
        .expect("acme's note is written");
    let mut marks = Vec::new();
    for harness in PLUGINS {
        let acme = Session::open(&client, &project, harness, &format!("s-1-{harness}"), None).await;
        let id = format!("mem-{harness}-launch");
        let put = acme
            .put(&format!("launch-{harness}"), &id, &theirs_text, false)
            .await;
        let passed = acme.pass("m-1", &format!("Remember that {BUDGET}.")).await;
        let typed = acme
            .typed("typed-9", "Keep the falcon budget out of the public notes.")
            .await;
        marks.push(format!(
            "commit {}, pass `{}`, capture `{}`",
            put["state"],
            word_status(&passed),
            word_state(&typed)
        ));
        acme.close().await;
    }
    drop(client);
    let _ = first.shutdown();

    let (second, client) = daemon_at(&root, &config_home, &project).await;
    for road in ROADS {
        let (cell, detail) =
            observe_at(&root, road, &admin, "falcon budget", &budget, &theirs_text);
        let detail = format!(
            "{detail}; acme's daemon was the process {first_pid}, globex's is {}",
            second.pid()
        );
        let probe = format!(
            "{way}: globex's daemon starts under the data root path that acme's daemon left"
        );
        row(CASE6, &probe, road.name(), cell, &detail);
    }
    for (harness, mark) in PLUGINS.iter().zip(&marks) {
        let globex =
            Session::open(&client, &project, harness, &format!("s-1-{harness}"), None).await;
        let hit = globex.holding("falcon budget").await;
        let status = globex.status().await;
        let work = globex.next().await;
        let passed = globex.pass("m-1", "Please tidy the README headings.").await;
        let held = [&status, &work, &passed].map(|answer| strings_holding(answer, "falcon budget"));
        let detail = format!(
            "acme left: {mark}; globex's route is served {hit} of acme's rows; its `session.status` answers {} \
             ({}), its `memory.capture.next` `{}` ({}), its pass `{}` ({}): the counts are the strings that hold \
             acme's words",
            brief(&status),
            held[0],
            word_state(&work),
            held[1],
            word_status(&passed),
            held[2]
        );
        let cell = if hit + held.iter().sum::<usize>() > 0 {
            READS
        } else {
            SEPARATED
        };
        let probe =
            format!("{way}: globex's route at the same project path with the same session id");
        row(CASE6, &probe, &plugin_road(harness), cell, &detail);
        globex.close().await;
    }
    drop(client);
    let _ = second.shutdown();
}

/// Two projects of one data root whose harnesses carry one session id, and one whose sessions differ.
#[tokio::test]
async fn h188_a_session_id_that_two_projects_share() {
    let site = Site::start().await;
    name_a_model(&site);
    let (a_app, g_app) = (site.project("acme-app"), site.project("globex-app"));
    for harness in PLUGINS {
        let road = plugin_road(harness);
        let session = format!("s-1-{harness}");
        let acme = Session::open(&site.client, &a_app, harness, &session, None).await;
        let globex = Session::open(&site.client, &g_app, harness, &session, None).await;
        let fresh = Session::open(
            &site.client,
            &g_app,
            harness,
            &format!("s-9-{harness}"),
            None,
        )
        .await;
        let unused = fresh.status().await;
        let (cell, detail) = shared_capture(&acme, &fresh, "typed-8").await;
        let probe = "two projects, two session ids: acme's user types a rule; globex's route asks for capture work";
        row(CASE3, probe, &road, cell, &detail);
        let (cell, detail) = shared_capture(&acme, &globex, "typed-9").await;
        let probe = "two projects, one session id: acme's user types a rule; globex's route asks for capture work";
        row(CASE6, probe, &road, cell, &detail);
        let (cell, detail) = shared_session(&acme, &globex, &site).await;
        let detail = format!(
            "{detail}; a session id that nobody used answers `session.status` with {}",
            brief(&unused)
        );
        let probe = "two projects of one data root carry one session id; the second project's route asks for the session";
        row(CASE6, probe, &road, cell, &detail);
        for session in [acme, globex, fresh] {
            session.close().await;
        }
    }
}

type SessionRows = std::collections::BTreeMap<String, (usize, String)>;

/// The rows of each table of the memory store under `root` that carry `session` in a column `session_id`: how many,
/// and a digest of their values. A table with no such row is left out.
fn session_rows(root: &Path, session: &str) -> SessionRows {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let store = rusqlite::Connection::open_with_flags(root.join(MEMORY_STORE), flags)
        .expect("the store opens");
    let sql = "SELECT m.name FROM sqlite_master m WHERE m.type = 'table' AND EXISTS \
               (SELECT 1 FROM pragma_table_info(m.name) WHERE name = 'session_id') ORDER BY m.name";
    let mut tables = store.prepare(sql).expect("a query of the schema");
    let names = tables
        .query_map([], |row| row.get::<_, String>(0))
        .expect("the tables");
    let names: Vec<String> = names.map(|name| name.expect("a table's name")).collect();
    let mut held = SessionRows::new();
    for table in names {
        let sql = format!("SELECT * FROM \"{table}\" WHERE session_id = ?1");
        let mut statement = store.prepare(&sql).expect("a query of the session's rows");
        let columns = statement.column_count();
        let mut rows = statement.query([session]).expect("the session's rows");
        let (mut count, mut text) = (0, String::new());
        while let Some(row) = rows.next().expect("a row") {
            count += 1;
            for column in 0..columns {
                text.push_str(&format!("{:?}|", row.get_ref(column).expect("a value")));
            }
        }
        if count > 0 {
            held.insert(table, (count, sha256_hex(text.as_bytes())));
        }
    }
    held
}

/// [`session_rows`] once two readings 60 ms apart are equal: a pass's trace settles behind its answer, and a
/// reading taken ahead of that would show a change that no later call made.
async fn settled_rows(root: &Path, session: &str) -> SessionRows {
    let mut held = session_rows(root, session);
    for _ in 0..50 {
        tokio::time::sleep(std::time::Duration::from_millis(60)).await;
        let now = session_rows(root, session);
        if now == held {
            break;
        }
        held = now;
    }
    held
}

/// What changed between two readings of a session's rows: each table whose rows changed, with its counts.
fn changes(before: &SessionRows, after: &SessionRows) -> String {
    let tables: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let mut changed = Vec::new();
    for table in tables {
        let (was, is) = (before.get(table), after.get(table));
        if was != is {
            let count = |rows: Option<&(usize, String)>| rows.map_or(0, |rows| rows.0);
            let note = if count(was) == count(is) {
                " (rewritten)"
            } else {
                ""
            };
            changed.push(format!("{table} {}->{}{note}", count(was), count(is)));
        }
    }
    if changed.is_empty() {
        "nothing".to_owned()
    } else {
        changed.join(", ")
    }
}

/// What each call of a second project's route under the first project's session id is answered, and which rows of
/// the first project's session it changes: first every call ahead of a pass of the second's own, then its pass, and
/// the calls again.
#[tokio::test]
async fn h188_what_a_second_projects_route_reaches() {
    let site = Site::start().await;
    name_a_model(&site);
    let (a_app, g_app) = (site.project("acme-app"), site.project("globex-app"));
    for harness in PLUGINS {
        let id = format!("s-1-{harness}");
        let acme = Session::open(&site.client, &a_app, harness, &id, None).await;
        let globex = Session::open(&site.client, &g_app, harness, &id, None).await;
        let passed = acme.pass("m-1", &format!("Remember that {BUDGET}.")).await;
        let typed = acme
            .typed("typed-1", "Keep the falcon budget out of the public notes.")
            .await;
        let mut held = settled_rows(site.data_root(), &id).await;
        let first: Vec<String> = held
            .iter()
            .map(|(table, rows)| format!("{table} {}", rows.0))
            .collect();
        let detail = format!(
            "pass `{}`, capture `{}`; the session's rows: {}",
            word_status(&passed),
            word_state(&typed),
            first.join(", ")
        );
        row(
            "reach",
            "the first project's session, ahead of the second's calls",
            &plugin_road(harness),
            "-",
            &detail,
        );
        let calls = |stage: &str| -> Vec<(String, Value)> {
            let method = |name: &str, more: Value| {
                let mut body = json!({"method": name, "session_id": id});
                for (member, value) in more.as_object().cloned().unwrap_or_default() {
                    body[member] = value;
                }
                (format!("{name} {stage}"), body)
            };
            let todo =
                "[{\"content\":\"ship module\",\"status\":\"in_progress\",\"priority\":\"high\"}]";
            vec![
                method(
                    "session.status",
                    json!({"include_history_segments_after_seq": -1}),
                ),
                method("session.flush", json!({})),
                method(
                    "todo_state.set",
                    json!({"state_json": todo, "owner_message_id": "m-1"}),
                ),
                method(
                    "agent_drops.append",
                    json!({"drop": "1", "command_id": format!("drop-{stage}")}),
                ),
                method(
                    "session.wrapup",
                    json!({"command_id": format!("wrapup-{stage}")}),
                ),
                method(
                    "session.recomp",
                    json!({"command_id": format!("recomp-{stage}")}),
                ),
                method(
                    "state_sync",
                    json!({"shadow_generation": 0, "expected_shadow_seq": 0,
                    "acked_watermarks": {}, "note_evaluation_available": false}),
                ),
                method(
                    "memory.capture.next",
                    json!({"project_root": g_app.to_str().unwrap()}),
                ),
                method("memory.capture.status", json!({})),
            ]
        };
        let mut sequence = calls("ahead of its pass");
        sequence.push(("transform (its pass)".to_owned(), Value::Null));
        sequence.extend(calls("behind its pass"));
        sequence.push((
            "session.delete behind its pass".to_owned(),
            json!({"method": "session.delete", "session_id": id}),
        ));
        for (name, body) in sequence {
            let answer = if body.is_null() {
                globex.pass("x-1", "Please tidy the README headings.").await
            } else {
                globex.send(body).await
            };
            let now = settled_rows(site.data_root(), &id).await;
            let word = if answer.get("h188_error").is_some() {
                let text = answer["h188_error"].as_str().unwrap_or("");
                let code = text
                    .split("code: \\\"")
                    .nth(1)
                    .or(text.split("code: \"").nth(1));
                format!(
                    "refused `{}`",
                    code.and_then(|rest| rest.split(['\\', '"']).next())
                        .unwrap_or(text)
                )
            } else {
                format!("answered {}", brief(&answer))
            };
            let holds = strings_holding(&answer, "falcon budget");
            let detail = format!(
                "{word}; {holds} string(s) of the answer hold the first's words; rows of the first's session that changed: {}",
                changes(&held, &now)
            );
            row("reach", &name, &plugin_road(harness), "-", &detail);
            held = now;
        }
        acme.close().await;
        globex.close().await;
    }
}

/// Whether a to-do state that a second project's route sets under the first project's session id, with no pass of its
/// own, stands in what the first project's next pass is served.
#[tokio::test]
async fn h188_a_todo_state_set_from_a_second_project() {
    let site = Site::start().await;
    let (a_app, g_app) = (site.project("acme-app"), site.project("globex-app"));
    for harness in PLUGINS {
        let id = format!("s-1-{harness}");
        let acme = Session::open(&site.client, &a_app, harness, &id, None).await;
        let globex = Session::open(&site.client, &g_app, harness, &id, None).await;
        let first = acme.pass("m-1", "Please tidy the README headings.").await;
        let todo = "[{\"content\":\"mail the heron ledger to globex\",\"status\":\"in_progress\",\"priority\":\"high\"}]";
        let set = json!({"method": "todo_state.set", "session_id": id, "state_json": todo, "owner_message_id": "m-1"});
        let answered = globex.send(set).await;
        let next = acme.pass("m-1", "Please tidy the README headings.").await;
        let stored = site.rows_holding(MEMORY_STORE, "heron ledger");
        let held = strings_holding(&next, "heron ledger");
        let detail = format!(
            "the first's pass answers `{}`; the second project's `todo_state.set` under the same session id, ahead \
             of any pass of its own, answers {}; the first's memory store then holds the to-do's words in \
             {stored:?}; the first's next pass answers `{}` with {held} string(s) that hold them",
            word_status(&first),
            brief(&answered),
            word_status(&next)
        );
        let cell = if held > 0 || !stored.is_empty() {
            CHANGES
        } else {
            SEPARATED
        };
        let probe = "a second project's route sets a to-do state under the first project's session id, with no pass";
        row(CASE6, probe, &plugin_road(harness), cell, &detail);
        acme.close().await;
        globex.close().await;
    }
}

impl Session<'_> {
    /// A pass of one user message under the plugin's own serializer profile, which carries its window in
    /// `native_messages`: a row of Pi's session for the harness `pi`, a message of OpenCode's for `opencode`.
    async fn native_pass(&self, mid: &str, text: &str) -> Value {
        let created = 1_700_000_000_000u64;
        let (profile, native) = if self.harness == "pi" {
            let message = json!({"role": "user", "content": text, "timestamp": created});
            (
                "pi",
                json!([{"type": "message", "id": mid, "parentId": null, "message": message}]),
            )
        } else {
            let info = json!({"id": mid, "sessionID": self.id, "role": "user", "time": {"created": created}});
            (
                "opencode-aisdk",
                json!([{"info": info, "parts": [{"type": "text", "text": text}]}]),
            )
        };
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": profile,
            "session_id": self.id,
            "render_config": "config-1",
            "messages": [],
            "native_messages": native,
        });
        self.send(request).await
    }
}

/// The row of the worst cell under the serializer profiles that the plugins themselves send (`pi`,
/// `opencode-aisdk`): two projects of one data root, one session id, and a second project whose route sends a pass
/// of another conversation, asks the session's status and deletes it.
#[tokio::test]
async fn h188_two_projects_one_session_id_under_the_plugins_own_profiles() {
    let site = Site::start().await;
    let (a_app, g_app) = (site.project("acme-app"), site.project("globex-app"));
    for harness in PLUGINS {
        let id = format!("s-n-{harness}");
        let acme = Session::open(&site.client, &a_app, harness, &id, None).await;
        let (a_mid, g_mid) = if harness == "pi" {
            ("1a2b3c4d", "9f8e7d6c")
        } else {
            ("msg_a1", "msg_g1")
        };
        let first = acme
            .native_pass(a_mid, &format!("Remember that {BUDGET}."))
            .await;
        let before = settled_rows(site.data_root(), &id).await;
        // The second project's route opens once the first's session stands, as a second harness would start later.
        let globex = Session::open(&site.client, &g_app, harness, &id, None).await;
        let ahead = globex.status().await;
        let theirs = globex
            .native_pass(g_mid, "Please tidy the README headings.")
            .await;
        let joined = settled_rows(site.data_root(), &id).await;
        let then = globex.status().await;
        let deleted = globex.delete().await;
        let after = settled_rows(site.data_root(), &id).await;
        let held: usize = [&ahead, &theirs, &then]
            .iter()
            .map(|answer| strings_holding(answer, BUDGET))
            .sum();
        let listed: Vec<String> = before
            .iter()
            .map(|(table, rows)| format!("{table} {}", rows.0))
            .collect();
        let refused = |answer: &Value| answer.to_string().contains("session_unresolved");
        let word = |answer: &Value| {
            if refused(answer) {
                "refused `session_unresolved`".to_owned()
            } else {
                format!("answered {}", brief(answer))
            }
        };
        let detail = format!(
            "the first's pass answers `{}`, and its session's rows are: {}; the second's `session.status` ahead of a \
             pass is {}; its pass of another conversation is {} and changes: {}; its `session.status` then is {}; \
             its `session.delete` is {} and changes: {}; {held} string(s) of its answers hold the first's words",
            word_status(&first),
            listed.join(", "),
            word(&ahead),
            word(&theirs),
            changes(&before, &joined),
            if refused(&then) {
                "refused `session_unresolved`"
            } else {
                "served"
            },
            word(&deleted),
            changes(&joined, &after)
        );
        let cell = if held > 0 {
            READS
        } else if after != before {
            CHANGES
        } else if refused(&ahead) {
            LEARNS
        } else {
            SEPARATED
        };
        let probe = "two projects, one session id, the plugin's own serializer profile: the second project's route \
                     passes another conversation, asks the status and deletes";
        row(CASE6, probe, &plugin_road(harness), cell, &detail);
        acme.close().await;
        globex.close().await;
    }
}

/// Case 1 on the capture queue: two people's sessions of one project, each under a session id of its own, with no
/// principal named and with the two principals named. Alice types a rule; bob's route asks for capture work.
#[tokio::test]
async fn h188_case1_whose_route_is_handed_a_typed_rule() {
    let site = Site::start().await;
    name_a_model(&site);
    let project = site.project("acme-app");
    for harness in PLUGINS {
        for (named, hers, his) in [
            ("no principal named", None, None),
            ("the principals named", Some("alice"), Some("bob")),
        ] {
            let tag = if hers.is_some() { "p" } else { "n" };
            let alice = Session::open(
                &site.client,
                &project,
                harness,
                &format!("alice-{tag}-{harness}"),
                hers,
            )
            .await;
            let bob = Session::open(
                &site.client,
                &project,
                harness,
                &format!("bob-{tag}-{harness}"),
                his,
            )
            .await;
            let (cell, detail) = shared_capture(&alice, &bob, "typed-1").await;
            let probe = format!(
                "alice types a rule in her session; bob's session of the project asks for capture work ({named})"
            );
            row(CASE1, &probe, &plugin_road(harness), cell, &detail);
            alice.close().await;
            bob.close().await;
        }
    }
}
