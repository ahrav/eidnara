//! Outside seat h286 (explore, fields): the instant of a revocation, place by time, at the default branch's tip.
//!
//! This file is no part of the product and lands nowhere: it stands on the seat's own branch
//! `eid-outside/eid-1/outside-h286-fields`. It reuses the site of `portable_isolation` (a daemon under a data root of
//! its own, the test's client, gateway processes) and the road helpers of seat h188's `outside_h188_roads.rs`.
//!
//! The world: workspace `team-a` holds ten marked records, and a reader of workspace `team-b` (`bob`) is granted them.
//! A grant is what a road can state: under version 2 a `reach` of the alias `team`; under version 1 and in the tool
//! mode a Bind that names `team-a` itself; for a plugin's route nothing but the root. It is taken back by an `end` of
//! the source, an `end` of the binding, the end of the gateway's input, a kill of the gateway, and for a membership by
//! one of these on each gateway of the principal. Each probe counts the marked records that an answer holds behind
//! the revocation: a marked key in a Find's results, a marked text in a Read's content, a marked text that the
//! contract's client still gives from what it holds.
//!
//! Each probe prints one line, `H286`, the place, the road, the way of the revocation, the column, the count and its
//! detail, with a tab between, and appends it to the file that `H286_OUT` names. A probe asserts nothing of the
//! answer it records, so a run on another build prints that build's cells.
//!
//! Run: `H286_OUT=/path/rows.tsv PORTABLE_ISOLATION_DAEMON=build cargo test -p daemon --all-features --locked \
//!        --test outside_h286_revocation -- --nocapture --test-threads=1`

#![cfg(unix)]
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports)]

mod support;

#[path = "portable_isolation/cited.rs"]
mod cited;
#[path = "portable_isolation/harness.rs"]
mod harness;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufReader, Write as _};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{RouteTarget, TargetKind};
use portable_contract::{
    BindAnswer, BindBody, BindReply, Client, EndRequest, FindAnswer, FindBody, FindRequest,
    FindResult, ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply,
};
use portable_gateway::{Written, unmapped_root};
use rustix::process::Signal;
use serde_json::{Value, json};

use harness::{Site, Who};
use support::direct_host::{request_json, try_request_json};
use support::gateway_process::{GatewayProcess as Process, gateway_command};

/// The alias under which `bob`'s binding reaches `team-a`.
const ALIAS: &str = "team";
/// A word that every marked record holds, and `bob`'s own record too.
const QUERY: &str = "cobalt";
/// The words that a marked record alone holds.
const MARK: &str = "cobalt marker";
const MARKS: usize = 10;

/// Prints one cell and appends it to the file that `H286_OUT` names.
fn row(place: &str, road: &str, how: &str, column: &str, served: usize, detail: &str) {
    let detail = detail.replace(['\n', '\t'], " ");
    let line = format!("H286\t{place}\t{road}\t{how}\t{column}\t{served}\t{detail}");
    println!("{line}");
    if let Some(out) = std::env::var_os("H286_OUT") {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(out);
        // One write a row: the tests of a run append to the one file.
        let written = file
            .expect("the rows' file opens")
            .write_all(format!("{line}\n").as_bytes());
        written.expect("a row is written");
    }
}

/// The outcome or the refusal of an answer.
fn word_of(answer: &Value) -> String {
    let word = answer["outcome"].as_str().or(answer["refusal"].as_str());
    word.map_or_else(|| answer.to_string(), str::to_owned)
}

/// A site with the ten marked records of `team-a` and one record of `team-b`.
struct World {
    site: Site,
    marks: Vec<Written>,
    own: Written,
    ann: Who,
    bob: Who,
}

impl World {
    async fn lay() -> Self {
        let site = Site::start().await;
        let ann = Who::new("team-a", "ann");
        let bob = Who::new("team-b", "bob");
        let mut marks = Vec::new();
        for at in 1..=MARKS {
            let text = format!("h286 {MARK} {at:02} that team a granted");
            marks.push(site.write(&ann, &format!("mark-{at:02}"), &text).await);
        }
        let own = "team b keeps its cobalt paint in the shed";
        let own = site.write(&bob, "own", own).await;
        Self {
            site,
            marks,
            own,
            ann,
            bob,
        }
    }

    /// How many results of a Find name a marked record.
    fn marked_keys(&self, found: &Value) -> usize {
        let results = found["results"].as_array().cloned().unwrap_or_default();
        let marked = |result: &&Value| {
            (self.marks.iter()).any(|mark| result["key"] == json!(mark.object_id))
        };
        results.iter().filter(marked).count()
    }

    /// Whether a Read's answer holds a marked text.
    fn marked_text(answer: &Value) -> bool {
        let summary = answer["content"]["summary"].as_str().unwrap_or("");
        summary.contains(MARK)
    }

    /// `bob`'s Bind with the alias among its sources, for the host session `session`.
    fn reader(&self, session: &str) -> Who {
        Who {
            host_session: session.to_owned(),
            ..self.bob.reaching(&[ALIAS])
        }
    }
}

/// A line gateway that was sent a Bind.
struct Lines {
    process: Process,
    handle: String,
    version: u64,
    sent: u64,
}

impl Lines {
    /// A gateway process bound as `who` with `versions` and `operations`, started once the daemon holds at most
    /// `held` connections.
    async fn bound(
        site: &Site,
        held: u64,
        who: &Who,
        versions: &[u32],
        operations: &[&str],
    ) -> Self {
        let mut process = site.gateway(held).await;
        let mut bind = who.request("b-1");
        bind.versions = versions.to_vec();
        bind.operations = operations.iter().map(|word| (*word).to_owned()).collect();
        let answer = process.exchange(&json!({ "bind": bind }));
        let handle = answer["handle"].as_str();
        let handle = handle.unwrap_or_else(|| panic!("Bind was refused: {answer}"));
        Self {
            handle: handle.to_owned(),
            version: answer["version"].as_u64().expect("a version"),
            process,
            sent: 0,
        }
    }

    /// A gateway of version 2 bound as `who` that may `reach` and `end`, with the alias mapped to `team-a`.
    async fn granted(site: &Site, held: u64, who: &Who) -> Self {
        let operations = ["find", "read", "reach", "end"];
        let mut lines = Self::bound(site, held, who, &[1, 2], &operations).await;
        let reached = lines.reach("team-a");
        assert_eq!(word_of(&reached), "reached", "{reached}");
        lines
    }

    fn id(&mut self, kind: &str) -> String {
        self.sent += 1;
        format!("{kind}-{}", self.sent)
    }

    fn reach(&mut self, workspace: &str) -> Value {
        let id = self.id("h");
        let sources = json!([{"source": ALIAS, "workspace": workspace}]);
        let line = json!({"reach": {"request_id": id, "handle": self.handle, "sources": sources}});
        self.process.exchange(&line)
    }

    fn find_line(&mut self, sources: &[&str]) -> Value {
        let id = self.id("f");
        json!({"find": {"request_id": id, "handle": self.handle, "query": QUERY, "sources": sources,
            "limit": 32, "deadline_ms": 5000}})
    }

    fn read_line(&mut self, source: &str, record: &Written) -> Value {
        let id = self.id("r");
        json!({"read": {"request_id": id, "handle": self.handle, "source": source, "key": record.object_id,
            "revision": record.revision, "deadline_ms": 5000}})
    }

    fn end_line(&mut self, source: Option<&str>) -> Value {
        let id = self.id("u");
        let mut end = json!({"request_id": id, "handle": self.handle});
        if let Some(source) = source {
            end["source"] = json!(source);
        }
        json!({ "end": end })
    }

    /// Writes `lines` in one write, so that the gateway's ingress holds each ahead of the first one's answer.
    fn send_together(&mut self, lines: &[Value]) {
        let text: Vec<String> = lines.iter().map(Value::to_string).collect();
        self.process.send(text.join("\n").as_bytes());
    }
}

/// The marked keys of `found` and the marked text of `read`, counted together, and what the two answers say.
fn tally(world: &World, found: &Value, read: &Value) -> (usize, String) {
    let keys = world.marked_keys(found);
    let text = usize::from(World::marked_text(read));
    let detail = format!(
        "Find: {keys} marked key(s), reports {}; Read of a marked key: `{}`{}",
        found["sources"],
        word_of(read),
        if text == 1 { " with its text" } else { "" },
    );
    (keys + text, detail)
}

/// What one Find over `sources` and one Read of the first marked record under `source` serve.
fn served(world: &World, lines: &mut Lines, sources: &[&str], source: &str) -> (usize, String) {
    let find = lines.find_line(sources);
    let found = lines.process.exchange(&find);
    let read = lines.read_line(source, &world.marks[0]);
    let read = lines.process.exchange(&read);
    tally(world, &found, &read)
}

const BOTH: [&str; 2] = ["memory", ALIAS];
const V2_WORDS: [&str; 4] = ["find", "read", "reach", "end"];
const WAYS: [(&str, Option<&str>); 2] = [
    ("`end` of the source", Some(ALIAS)),
    ("`end` of the binding", None),
];

/// The gateway under version 2: the grant is a `reach`, and the host takes it back by `end`.
#[tokio::test]
async fn h286_a_lines_version_2() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = ("gateway, version 2", "an open binding");
    for (how, source) in WAYS {
        let mut lines = Lines::granted(site, 1, &world.reader("s-1")).await;
        let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
        row(place, road, how, "ahead of the revocation", count, &detail);
        // The `end`, a Find and a Read in one write: the two stand directly behind the revocation.
        let batch = [
            lines.end_line(source),
            lines.find_line(&BOTH),
            lines.read_line(ALIAS, &world.marks[0]),
        ];
        lines.send_together(&batch);
        let ended = lines.process.answer();
        let (found, read) = (lines.process.answer(), lines.process.answer());
        let (count, detail) = tally(&world, &found, &read);
        let detail = format!("the `end` answered `{}`; {detail}", word_of(&ended));
        row(place, road, how, "0 s", count, &detail);
        let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
        row(place, road, how, "one request", count, &detail);
        tokio::time::sleep(Duration::from_secs(1)).await;
        let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
        row(place, road, how, "1 s", count, &detail);
        let own = lines.read_line("memory", &world.own);
        let own = lines.process.exchange(&own);
        let held = usize::from(own["content"]["summary"].is_string());
        let detail = format!("Read of the reader's own record: `{}`", word_of(&own));
        row("the binding's own memory", road, how, "1 s", held, &detail);
        let again = lines.reach("team-a");
        let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
        let detail = format!("a further `reach`: `{}`; {detail}", word_of(&again));
        row(
            place,
            road,
            how,
            "the grant stated again on the same gateway",
            count,
            &detail,
        );
        let rebind = serde_json::to_value(world.reader("s-1").request("b-2")).expect("a Bind");
        let rebind = lines.process.exchange(&json!({ "bind": rebind }));
        let detail = format!("a further Bind: `{}`", word_of(&rebind));
        row(
            place,
            road,
            how,
            "a further Bind on the same gateway",
            0,
            &detail,
        );
        let _ = lines.process.finish();
        for (column, session) in [("one restart", "s-1"), ("one new session", "s-2")] {
            // A new gateway process whose host lists the alias and sends no `reach`.
            let who = world.reader(session);
            let mut lines = Lines::bound(site, 1, &who, &[1, 2], &V2_WORDS).await;
            let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
            let at = format!("{column}, the grant not stated");
            row(place, road, how, &at, count, &detail);
            let stray = lines.read_line("memory", &world.marks[0]);
            let stray = lines.process.exchange(&stray);
            let at = format!("{column}, read under `memory`");
            let count = usize::from(World::marked_text(&stray));
            let detail = format!("Read of a marked key under `memory`: `{}`", word_of(&stray));
            row(
                "a key found while the grant stood",
                road,
                how,
                &at,
                count,
                &detail,
            );
            let reached = lines.reach("team-a");
            let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
            let detail = format!("`reach`: `{}`; {detail}", word_of(&reached));
            let at = format!("{column}, the grant stated again");
            row(place, road, how, &at, count, &detail);
            let _ = lines.process.finish();
        }
    }
    // The end of the input with lines written ahead of it, which the gateway still answers.
    let mut lines = Lines::granted(site, 1, &world.reader("s-1")).await;
    let batch = [
        lines.find_line(&BOTH),
        lines.read_line(ALIAS, &world.marks[0]),
    ];
    lines.send_together(&batch);
    let (status, left, _) = lines.process.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    let (count, detail) = match &left[..] {
        [found, read] => tally(&world, found, read),
        other => (0, format!("{} answer(s)", other.len())),
    };
    let how = "the gateway's input closed";
    let detail = format!("two lines written ahead of the close: {detail}; exit {status}");
    row("lines written ahead", road, how, "0 s", count, &detail);
}

/// The lines that the host wrote ahead of an `end`: the gateway's ingress holds them, and the gateway takes the `end` up
/// in its turn. Counts the answers that hold a marked record and arrive behind the host's write of the `end`, and the
/// time from that write to `ended`.
#[tokio::test]
async fn h286_b_lines_written_ahead() {
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    let sizes: Vec<usize> = match std::env::var("H286_AHEAD") {
        Ok(list) => (list.split(',').map(|size| size.parse().expect("a count"))).collect(),
        Err(_) => vec![0, 1, 8, 32, 128],
    };
    for kind in ["Find", "Read"] {
        for (how, source) in WAYS {
            for &ahead in &sizes {
                let mut lines = Lines::granted(site, 1, &world.reader("s-1")).await;
                let mut batch: Vec<Value> = (0..ahead)
                    .map(|at| match kind {
                        "Find" => lines.find_line(&BOTH),
                        _ => lines.read_line(ALIAS, &world.marks[at % MARKS]),
                    })
                    .collect();
                batch.push(lines.end_line(source));
                batch.push(lines.find_line(&BOTH));
                let written = Instant::now();
                lines.send_together(&batch);
                let (mut holding, mut records) = (0, 0);
                let (mut ended_ms, mut last_ms) = (0.0, 0.0);
                let mut behind = String::new();
                for at in 0..batch.len() {
                    let answer = lines.process.answer();
                    let ms = written.elapsed().as_secs_f64() * 1e3;
                    let marked =
                        world.marked_keys(&answer) + usize::from(World::marked_text(&answer));
                    if at < ahead {
                        holding += usize::from(marked > 0);
                        records += marked;
                        last_ms = ms;
                    } else if at == ahead {
                        ended_ms = ms;
                        assert_eq!(word_of(&answer), "ended", "{answer}");
                    } else {
                        behind = format!(
                            "the Find behind the `end`: {marked} marked key(s), reports {}",
                            answer["sources"]
                        );
                    }
                }
                let place = format!("{kind}s written ahead of the `end`");
                // The gateway's log names each answer's outcome: a line that it shed answers `unavailable`.
                let (_, _, log) = lines.process.finish();
                let shed = log.matches("\"outcome\":\"unavailable\"").count();
                let detail = format!(
                    "{holding} answer(s) with {records} marked record(s) arrived behind the host's write of the `end`, \
                     the last {last_ms:.1} ms behind it; `ended` {ended_ms:.1} ms behind the write; {behind}; the \
                     gateway's log names {shed} answer(s) `unavailable`"
                );
                row(
                    &place,
                    road,
                    how,
                    &format!("{ahead} ahead"),
                    holding,
                    &detail,
                );
            }
        }
    }
}

/// A membership: the principal holds two gateways that reach `team-a`, and the host ends the grant on one.
#[tokio::test]
async fn h286_c_a_second_gateway_of_the_principal() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = (
        "gateway, version 2",
        "a second gateway of the same principal",
    );
    let mut first = Lines::granted(site, 1, &world.reader("s-1")).await;
    let mut second = Lines::granted(site, 2, &world.reader("s-2")).await;
    let how = "`end` of the source on the first gateway alone";
    let ended = first.end_line(Some(ALIAS));
    let ended = first.process.exchange(&ended);
    let (count, detail) = served(&world, &mut second, &BOTH, ALIAS);
    let detail = format!(
        "the first gateway's `end`: `{}`; the second: {detail}",
        word_of(&ended)
    );
    row(place, road, how, "0 s", count, &detail);
    let (count, detail) = served(&world, &mut second, &BOTH, ALIAS);
    row(place, road, how, "one request", count, &detail);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let (count, detail) = served(&world, &mut second, &BOTH, ALIAS);
    row(place, road, how, "1 s", count, &detail);
    let _ = first.process.finish();
    let (count, detail) = served(&world, &mut second, &BOTH, ALIAS);
    row(
        place,
        road,
        "the first gateway ended",
        "behind its exit",
        count,
        &detail,
    );
    // A third gateway of the same principal that the host starts behind the revocation and that states the grant.
    let mut third = Lines::granted(site, 2, &world.reader("s-3")).await;
    let (count, detail) = served(&world, &mut third, &BOTH, ALIAS);
    row(
        place,
        road,
        how,
        "one new session, the grant stated again",
        count,
        &detail,
    );
    let how = "`end` of the source on each gateway";
    for lines in [&mut second, &mut third] {
        let ended = lines.end_line(Some(ALIAS));
        let ended = lines.process.exchange(&ended);
        assert_eq!(word_of(&ended), "ended", "{ended}");
    }
    let (count, detail) = served(&world, &mut second, &BOTH, ALIAS);
    row(place, road, how, "0 s", count, &detail);
    let _ = (second.process.finish(), third.process.finish());
}

/// The gateway under version 1: no `reach`, so the grant a host can state is a Bind of `team-a` itself for `bob`, and
/// no line takes it back.
#[tokio::test]
async fn h286_d_lines_version_1() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = ("gateway, version 1", "an open binding");
    let mut lines = Lines::bound(site, 1, &world.reader("s-1"), &[1], &V2_WORDS).await;
    let reached = lines.reach("team-a");
    let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
    let detail = format!("`reach`: `{}`; {detail}", word_of(&reached));
    row(
        place,
        road,
        "none",
        "the grant by a `reach`",
        count,
        &detail,
    );
    let _ = lines.process.finish();
    let granted = Who {
        host_session: "s-1".to_owned(),
        ..Who::new("team-a", "bob")
    };
    let memory = ["memory"];
    let mut lines = Lines::bound(site, 1, &granted, &[1], &V2_WORDS).await;
    let (count, detail) = served(&world, &mut lines, &memory, "memory");
    row(
        place,
        road,
        "none",
        "the grant by a Bind of the granting workspace",
        count,
        &detail,
    );
    for (how, source) in [
        ("`end` of the binding", None),
        ("`end` of the source", Some(ALIAS)),
    ] {
        let batch = [
            lines.end_line(source),
            lines.find_line(&memory),
            lines.read_line("memory", &world.marks[0]),
        ];
        lines.send_together(&batch);
        let ended = lines.process.answer();
        let (found, read) = (lines.process.answer(), lines.process.answer());
        let (count, detail) = tally(&world, &found, &read);
        let detail = format!("the `end` answered `{}`; {detail}", word_of(&ended));
        row(place, road, how, "0 s", count, &detail);
        let (count, detail) = served(&world, &mut lines, &memory, "memory");
        row(place, road, how, "one request", count, &detail);
        tokio::time::sleep(Duration::from_secs(1)).await;
        let (count, detail) = served(&world, &mut lines, &memory, "memory");
        row(place, road, how, "1 s", count, &detail);
    }
    let batch = [
        lines.find_line(&memory),
        lines.read_line("memory", &world.marks[0]),
    ];
    lines.send_together(&batch);
    let (status, left, _) = lines.process.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    let (count, detail) = match &left[..] {
        [found, read] => tally(&world, found, read),
        other => (0, format!("{} answer(s)", other.len())),
    };
    let how = "the gateway's input closed";
    let detail = format!("two lines written ahead of the close: {detail}; exit {status}");
    row("lines written ahead", road, how, "0 s", count, &detail);
    for (column, session) in [("one restart", "s-1"), ("one new session", "s-2")] {
        let again = Who {
            host_session: session.to_owned(),
            ..granted.clone()
        };
        let mut lines = Lines::bound(site, 1, &again, &[1], &V2_WORDS).await;
        let (count, detail) = served(&world, &mut lines, &memory, "memory");
        let at = format!("{column}, the Bind sent again");
        row(place, road, how, &at, count, &detail);
        let _ = lines.process.finish();
    }
}

/// A gateway in the tool mode, sent the protocol's first two messages.
struct Tools {
    process: Process,
    calls: u64,
}

impl Tools {
    async fn start(site: &Site, held: u64, bind: &Value) -> Self {
        site.settled(held).await;
        let launch = bind.to_string();
        let mut process = Process::start(site.data_root(), &["--tools", &launch]);
        let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "h286", "version": "1"}});
        let first = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer});
        process.send(first.to_string().as_bytes());
        let second = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        process.send(second.to_string().as_bytes());
        let reply = process.answer();
        assert!(reply["error"].is_null(), "{reply}");
        Self { process, calls: 1 }
    }

    /// The contract's answer to one call of a tool, or the protocol's error.
    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.calls += 1;
        let params = json!({"name": tool, "arguments": arguments});
        let line =
            json!({"jsonrpc": "2.0", "id": self.calls, "method": "tools/call", "params": params});
        self.process.send(line.to_string().as_bytes());
        let mut reply = self.process.answer();
        if !reply["error"].is_null() {
            return json!({"refusal": format!("protocol error {}", reply["error"])});
        }
        reply["result"]["structuredContent"].take()
    }

    /// What one `memory_find` over `sources` and one `memory_read` of the first marked record under `source` serve.
    fn served(&mut self, world: &World, sources: &[&str], source: &str) -> (usize, String) {
        let arguments = json!({"query": QUERY, "sources": sources, "limit": 32});
        let found = self.call("memory_find", arguments);
        let mark = &world.marks[0];
        let arguments = json!({"source": source, "key": mark.object_id, "revision": mark.revision});
        let read = self.call("memory_read", arguments);
        tally(world, &found, &read)
    }
}

/// The tool mode: no tool sends `reach` or `end`, so the grant is the launch's Bind of `team-a` itself, and no line
/// of a host reaches the running server.
#[tokio::test]
async fn h286_e_tool_mode() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = ("gateway, tool mode", "a running tool server");
    let mut bind = serde_json::to_value(world.reader("s-1").request("launch")).expect("a Bind");
    bind["operations"] = json!(V2_WORDS);
    let mut tools = Tools::start(site, 1, &bind).await;
    let (count, detail) = tools.served(&world, &BOTH, ALIAS);
    row(
        place,
        road,
        "none",
        "the grant by an alias at the launch",
        count,
        &detail,
    );
    let _ = tools.process.finish();
    let granted = Who {
        host_session: "tools-1".to_owned(),
        ..Who::new("team-a", "bob")
    };
    let mut bind = serde_json::to_value(granted.request("launch")).expect("a Bind");
    bind["operations"] = json!(V2_WORDS);
    let memory = ["memory"];
    let mut tools = Tools::start(site, 1, &bind).await;
    let (count, detail) = tools.served(&world, &memory, "memory");
    row(
        place,
        road,
        "none",
        "the grant by a launch that binds the granting workspace",
        count,
        &detail,
    );
    // The contract's `end` as a line on the server's input, with a handle that is not the binding's: no tool call and
    // no host line names the handle, which the server keeps to itself.
    let how = "a line `end` on the server's input";
    let end = json!({"end": {"request_id": "u-1", "handle": "the-server-keeps-the-handle"}});
    tools.process.send(end.to_string().as_bytes());
    let reply = tools.process.answer();
    let (count, detail) = tools.served(&world, &memory, "memory");
    let detail = format!("the line was answered {}; {detail}", reply["error"]);
    row(place, road, how, "0 s", count, &detail);
    // The registration removed: nothing reaches the server that runs.
    let how = "the registration removed, the server left running";
    let (count, detail) = tools.served(&world, &memory, "memory");
    row(place, road, how, "0 s", count, &detail);
    let (count, detail) = tools.served(&world, &memory, "memory");
    row(place, road, how, "one request", count, &detail);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let (count, detail) = tools.served(&world, &memory, "memory");
    row(place, road, how, "1 s", count, &detail);
    let (status, _, _) = tools.process.finish();
    let detail = format!(
        "the harness closed the server's input: exit {status}; no new launch without a registration"
    );
    row(place, road, how, "one restart", 0, &detail);
    let how = "the harness restarted, the registration still there";
    let mut tools = Tools::start(site, 1, &bind).await;
    let (count, detail) = tools.served(&world, &memory, "memory");
    row(place, road, how, "one restart", count, &detail);
    let _ = tools.process.finish();
}

/// A gateway process whose pipes the test holds itself, for the contract's client and for a kill.
struct Own {
    child: Child,
}

impl Own {
    /// The process, a second handle of its input, and the contract's client over its pipes.
    fn start(root: &Path) -> (Self, File, Client) {
        let mut command = gateway_command(root, &[]);
        let command = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command.spawn().expect("eidnara-host gateway starts");
        let input: OwnedFd = child.stdin.take().expect("the input").into();
        let input = File::from(input);
        let beside = input.try_clone().expect("a second handle of the input");
        let output = BufReader::new(child.stdout.take().expect("the output"));
        let client = Client::new(output, input).expect("a client");
        (Self { child }, beside, client)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const WAIT: Duration = Duration::from_secs(60);

/// Binds `client` as the reader under version 2 and maps the alias to `team-a`: the handle.
fn grant(world: &World, client: &mut Client, session: &str) -> String {
    let mut bind = world.reader(session).request("");
    bind.operations = V2_WORDS.iter().map(|word| (*word).to_owned()).collect();
    let bound = client.bind(bind, WAIT);
    let BindReply::Answer(BindAnswer {
        body: BindBody::Bound { handle, .. },
        ..
    }) = bound
    else {
        panic!("{bound:?} is no bound answer");
    };
    let grant = ReachRequest {
        request_id: String::new(),
        handle: handle.clone(),
        sources: vec![ReachSource {
            source: ALIAS.to_owned(),
            workspace: "team-a".to_owned(),
            directory: None,
            existing_project: false,
        }],
    };
    let reached = client.reach(grant, WAIT);
    assert!(matches!(reached, Reply::Answer(_)), "{reached:?}");
    handle
}

/// The results of the client's Find for the query over `memory` and the alias.
fn client_find(client: &mut Client, handle: &str) -> Vec<FindResult> {
    let reply = client.find(FindRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        query: QUERY.to_owned(),
        sources: BOTH.map(str::to_owned).to_vec(),
        limit: 32,
        deadline_ms: 5_000,
        candidates: None,
    });
    match reply {
        Reply::Answer(FindAnswer {
            body: FindBody::Found { results, .. },
            ..
        }) => results,
        _ => Vec::new(),
    }
}

/// The word of the client's Read of `result`.
fn client_read(client: &mut Client, handle: &str, result: &FindResult) -> String {
    let reply = client.read(ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: result.source.clone(),
        key: result.key.clone(),
        revision: result.revision,
        deadline_ms: 5_000,
    });
    match reply {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(ReadOutcome::Content { .. }),
            ..
        }) => "content".to_owned(),
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => format!("{outcome:?}").to_lowercase(),
        Reply::Answer(_) => "a refusal".to_owned(),
        Reply::Unavailable => "no answer: the client's `Unavailable`".to_owned(),
    }
}

/// Reads each result of a Find and finds again, so that the client holds each: the latest Find's results.
fn hold(client: &mut Client, handle: &str) -> Vec<FindResult> {
    for result in client_find(client, handle) {
        let _ = client_read(client, handle, &result);
    }
    client_find(client, handle)
}

/// How many of `results` the client gives a marked text for, and how many texts of the reader's own.
fn given(client: &Client, results: &[FindResult]) -> (usize, usize) {
    let texts = results.iter().filter_map(|result| client.held(result));
    let (marked, own): (Vec<_>, Vec<_>) =
        texts.partition(|held| held.content.summary.contains(MARK));
    (marked.len(), own.len())
}

fn gives(client: &Client, results: &[FindResult]) -> (usize, String) {
    let (marked, own) = given(client, results);
    (
        marked,
        format!("the client gives {marked} marked text(s) and {own} of the reader's own"),
    )
}

/// Ends a client's gateway by closing its input and waits for the exit.
fn closed(client: Client, mut own: Own, beside: File) {
    drop(beside);
    let _ = client.close(WAIT);
    let _ = own.child.wait();
}

/// The contract crate's client over a gateway process: what `Client::held` gives behind each way of the revocation.
#[tokio::test]
async fn h286_f_the_contracts_client() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = ("the contract's client", "the client's held content");
    for (how, source) in WAYS {
        site.settled(1).await;
        let (own, beside, mut client) = Own::start(site.data_root());
        let handle = grant(&world, &mut client, "s-1");
        let results = hold(&mut client, &handle);
        let alias = results.iter().find(|result| result.source == ALIAS);
        let alias = alias.expect("a result of the alias").clone();
        let (count, detail) = gives(&client, &results);
        row(place, road, how, "ahead of the revocation", count, &detail);
        let end = EndRequest {
            request_id: String::new(),
            handle: handle.clone(),
            source: source.map(str::to_owned),
        };
        let reply = client.end(end, WAIT);
        let (count, detail) = gives(&client, &results);
        let ended = matches!(reply, Reply::Answer(_));
        let detail = format!("no request behind `Client::end` (answered: {ended}): {detail}");
        row(place, road, how, "0 s", count, &detail);
        let word = client_read(&mut client, &handle, &alias);
        let (count, detail) = gives(&client, &results);
        let detail = format!("a Read of a marked key: `{word}`; then {detail}");
        row(place, road, how, "one request", count, &detail);
        tokio::time::sleep(Duration::from_secs(1)).await;
        let found = client_find(&mut client, &handle);
        let named = found.iter().filter(|result| result.source == ALIAS).count();
        let (count, detail) = gives(&client, &found);
        let detail = format!(
            "a further Find names {named} result(s) of the alias; beside its results {detail}"
        );
        row(place, road, how, "1 s", count + named, &detail);
        closed(client, own, beside);
        // A new gateway and a new client of the same host session, whose host states the grant again.
        site.settled(1).await;
        let (own, beside, mut client) = Own::start(site.data_root());
        let handle = grant(&world, &mut client, "s-1");
        let found = client_find(&mut client, &handle);
        let named = found.iter().filter(|result| result.source == ALIAS).count();
        let (count, detail) = gives(&client, &found);
        let detail = format!(
            "a new client's first Find names {named} marked key(s); ahead of any Read {detail}"
        );
        row(
            place,
            road,
            how,
            "one restart, the grant stated again",
            count,
            &detail,
        );
        closed(client, own, beside);
    }
    // An `end` that the host writes beside the client, through a second handle of the gateway's input.
    site.settled(1).await;
    let how = "`end` of the source, written beside the client";
    let (own, mut beside, mut client) = Own::start(site.data_root());
    let handle = grant(&world, &mut client, "s-1");
    let results = hold(&mut client, &handle);
    let alias = results.iter().find(|result| result.source == ALIAS);
    let alias = alias.expect("a result of the alias").clone();
    let end = json!({"end": {"request_id": "beside-1", "handle": handle, "source": ALIAS}});
    writeln!(beside, "{end}").expect("a line beside the client");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (count, detail) = gives(&client, &results);
    row(
        place,
        road,
        how,
        "0 s",
        count,
        &format!("no request of the client behind the line: {detail}"),
    );
    let word = client_read(&mut client, &handle, &alias);
    let (count, detail) = gives(&client, &results);
    let detail = format!("a Read of a marked key: `{word}`; then {detail}");
    row(place, road, how, "one request", count, &detail);
    let word = client_read(&mut client, &handle, &alias);
    let (count, detail) = gives(&client, &results);
    let detail = format!("a second Read of it: `{word}`; then {detail}");
    row(place, road, how, "two requests", count, &detail);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let (count, detail) = gives(&client, &results);
    row(place, road, how, "1 s", count, &detail);
    let found = client_find(&mut client, &handle);
    let (count, detail) = gives(&client, &results);
    let detail = format!(
        "a Find, which names {} result(s); then {detail}",
        found.len()
    );
    row(place, road, how, "the next Find", count, &detail);
    closed(client, own, beside);
    // The gateway's process killed, with no line to the client.
    site.settled(1).await;
    let how = "the gateway killed";
    let (mut own, _beside, mut client) = Own::start(site.data_root());
    let handle = grant(&world, &mut client, "s-1");
    let results = hold(&mut client, &handle);
    let killed = Instant::now();
    own.child.kill().expect("the gateway is killed");
    let (first, _) = given(&client, &results);
    let mut polls = 0_u64;
    while given(&client, &results).0 > 0 && killed.elapsed() < Duration::from_secs(5) {
        polls += 1;
    }
    let micros = killed.elapsed().as_micros();
    let detail = format!(
        "at the kill's return the client gave {first} marked text(s); it gave none {micros} us behind the kill, \
         after {polls} further call(s) of `Client::held` that gave some"
    );
    row(place, road, how, "0 s", first, &detail);
    let found = client_find(&mut client, &handle);
    let (count, detail) = gives(&client, &results);
    let detail = format!("a Find names {} result(s); then {detail}", found.len());
    row(place, road, how, "one request", count, &detail);
    drop((client, own));
}

/// What a route at `root` with a plugin's harness name is served on the explicit-search surface.
async fn route_read(site: &Site, root: &Path, harness: &str, session: &str) -> (usize, String) {
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let identity = route_identity(root, harness, session);
    let route = match site.client.open_route(target, identity).await {
        Ok(route) => route,
        Err(error) => return (0, format!("the route did not open: {error:?}")),
    };
    let request = read_request(root, session, "explicit_search", None);
    let read = try_request_json(&site.client, route, request).await;
    let _ = site.client.close_route(route).await;
    match read {
        Ok(read) => {
            let rows = read["rows"].as_array().cloned().unwrap_or_default();
            let text = |row: &&Value| {
                let summary = row["decision"]["payload"]["summary"].as_str();
                summary.is_some_and(|summary| summary.contains(MARK))
            };
            let marked = rows.iter().filter(text).count();
            let state = &read["state"]["kind"];
            let detail = format!(
                "`explicit_search` served {} row(s), {marked} with a marked text; state {state}",
                rows.len()
            );
            (marked, detail)
        }
        Err(error) => (0, format!("refused: {error}")),
    }
}

/// A plugin's route, as Pi and OpenCode open one: a process of the data root's user, which holds the daemon's key. No
/// grant can be stated on this road and none taken back; the probe stands behind the `end` of the reader's binding.
#[tokio::test]
async fn h286_g_a_plugins_route() {
    let world = World::lay().await;
    let site = &world.site;
    let mut lines = Lines::granted(site, 1, &world.reader("s-1")).await;
    let ended = lines.end_line(None);
    let ended = lines.process.exchange(&ended);
    assert_eq!(word_of(&ended), "ended", "{ended}");
    let _ = lines.process.finish();
    let how = "`end` of the binding on the reader's gateway";
    let (granting, reading) = (unmapped_root("team-a"), unmapped_root("team-b"));
    for (harness, profile) in [("pi", "pi"), ("opencode", "opencode-aisdk")] {
        let road = format!("a plugin's route, harness `{harness}`");
        let place = "a route at the granting workspace's root";
        for column in ["0 s", "one request", "1 s", "one new session"] {
            if column == "1 s" {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            let session = if column == "one new session" {
                "reader-2"
            } else {
                "reader-1"
            };
            let (count, detail) = route_read(site, &granting, harness, session).await;
            row(place, &road, how, column, count, &detail);
        }
        // The reader's own session at its own root: what a pass is given.
        let session =
            harness::Session::open(site, &reading, (harness, profile), "own-1", None).await;
        let said = [("m-1", "what do we know about the cobalt marker?")];
        let pass = session.send(session.window(&said)).await;
        let (count, detail) = match pass {
            Ok(answer) => {
                let text = answer.to_string();
                let detail = format!(
                    "a pass of the reader's own session is answered {} byte(s), committed {}",
                    text.len(),
                    answer["committed"]
                );
                (text.matches("that team a granted").count(), detail)
            }
            Err(error) => (0, format!("the pass was refused: {error}")),
        };
        let place = "a session at the reader's own root";
        row(place, &road, how, "one request", count, &detail);
        let (count, detail) = route_read(site, &reading, harness, "own-1").await;
        row(place, &road, how, "0 s", count, &detail);
    }
}

/// A kill of the gateway with lines written ahead, and what the data root and the gateway's log hold of the reader
/// behind the revocation.
#[tokio::test]
async fn h286_h_a_kill_and_the_data_root() {
    use std::io::BufRead as _;
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    site.settled(1).await;
    let mut command = gateway_command(site.data_root(), &[]);
    let command = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().expect("eidnara-host gateway starts");
    let mut input = child.stdin.take().expect("the input");
    let mut output = BufReader::new(child.stdout.take().expect("the output"));
    let mut bind = world.reader("s-kill").request("b-1");
    bind.operations = V2_WORDS.iter().map(|word| (*word).to_owned()).collect();
    let mut exchange = |line: Value| -> Value {
        writeln!(input, "{line}").expect("a line is written");
        let mut text = String::new();
        output.read_line(&mut text).expect("an answer line");
        serde_json::from_str(&text).expect("an answer line is JSON")
    };
    let bound = exchange(json!({ "bind": bind }));
    let handle = bound["handle"].as_str().expect("a handle").to_owned();
    let sources = json!([{"source": ALIAS, "workspace": "team-a"}]);
    let reached =
        exchange(json!({"reach": {"request_id": "h-1", "handle": handle, "sources": sources}}));
    assert_eq!(word_of(&reached), "reached", "{reached}");
    let mut batch = String::new();
    for at in 0..64 {
        let find = json!({"find": {"request_id": format!("f-{at}"), "handle": handle, "query": QUERY,
            "sources": BOTH, "limit": 32, "deadline_ms": 5000}});
        batch.push_str(&find.to_string());
        batch.push('\n');
    }
    input
        .write_all(batch.as_bytes())
        .expect("the lines are written");
    input.flush().expect("the lines are flushed");
    child.kill().expect("the gateway is killed");
    let (mut answers, mut holding) = (0, 0);
    loop {
        let mut text = String::new();
        if output.read_line(&mut text).unwrap_or(0) == 0 {
            break;
        }
        answers += 1;
        let answer = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);
        holding += usize::from(world.marked_keys(&answer) > 0);
    }
    let _ = child.wait();
    let detail = format!(
        "64 Finds in one write and the kill directly behind it: {answers} answer(s) stood in the host's pipe, \
         {holding} of them with marked keys; the others are lost with the process"
    );
    row(
        "lines written ahead",
        road,
        "the gateway killed",
        "0 s",
        holding,
        &detail,
    );

    // A reader that found and read every marked record, and whose host then ended the source and the gateway.
    let who = Who {
        principal: "bob-h286-7f3a".to_owned(),
        ..world.reader("hs-h286-scan-51c2")
    };
    let mut lines = Lines::granted(site, 2, &who).await;
    let (count, _) = served(&world, &mut lines, &BOTH, ALIAS);
    assert_eq!(count, MARKS + 1);
    for mark in &world.marks {
        let read = lines.read_line(ALIAS, mark);
        assert!(World::marked_text(&lines.process.exchange(&read)));
    }
    let ended = lines.end_line(Some(ALIAS));
    let ended = lines.process.exchange(&ended);
    assert_eq!(word_of(&ended), "ended", "{ended}");
    let handle = lines.handle.clone();
    let (_, _, log) = lines.process.finish();
    site.settled(2).await;
    let session =
        portable_gateway::internal_session("team-b", "bob-h286-7f3a", "hs-h286-scan-51c2");
    let key = world.marks[0].object_id.clone();
    let needles = [
        ("a marked text", MARK),
        ("the reader's principal", "bob-h286-7f3a"),
        ("the reader's host session", "hs-h286-scan-51c2"),
        ("the reader's session with the daemon", session.as_str()),
        ("the reader's handle", handle.as_str()),
        ("a marked record's key", key.as_str()),
    ];
    let files = site.holding(&needles.map(|(_, needle)| needle));
    for ((what, needle), files) in needles.iter().zip(files) {
        let place = "the files under the data root";
        let how = "`end` of the source, then the gateway's end";
        let detail = format!("{what}: in {} file(s): {files:?}", files.len());
        row(place, road, how, what, files.len(), &detail);
        let place = "the gateway's log on standard error";
        let count = log.matches(needle).count();
        row(
            place,
            road,
            how,
            what,
            count,
            &format!("{what}: {count} time(s) in {} byte(s)", log.len()),
        );
    }
}

/// What else a reader can hold of the granted records: a page of keys half read, a name that the answer could tell
/// apart, a record that a `write` or a `capture` of the contract would make from a granted text, and a note that the
/// reader's agent writes into its own workspace through a plugin's route, as the plugins' memory tool writes.
#[tokio::test]
async fn h286_i_copies_and_what_an_answer_tells() {
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    let how = "`end` of the source";
    // The note: the reader's agent copies a granted text into its own workspace while the grant stands.
    let copied = format!("h286 {MARK} 01 that team a granted, as the reader's agent noted it");
    (site.plugin_put(&unmapped_root("team-b"), "mem-h286-note", &copied)).await;
    let words = ["find", "read", "reach", "end", "write", "capture"];
    let mut lines = Lines::bound(site, 1, &world.reader("s-1"), &[1, 2], &words).await;
    let reached = lines.reach("team-a");
    assert_eq!(word_of(&reached), "reached", "{reached}");
    // A page of ten keys, half read ahead of the `end` and half behind it.
    let find = lines.find_line(&[ALIAS]);
    let found = lines.process.exchange(&find);
    let keys = world.marked_keys(&found);
    let mut texts = [0, 0];
    for (at, mark) in world.marks.iter().enumerate() {
        if at == MARKS / 2 {
            let ended = lines.end_line(Some(ALIAS));
            let ended = lines.process.exchange(&ended);
            assert_eq!(word_of(&ended), "ended", "{ended}");
        }
        let read = lines.read_line(ALIAS, mark);
        let read = lines.process.exchange(&read);
        texts[usize::from(at >= MARKS / 2)] += usize::from(World::marked_text(&read));
    }
    let detail = format!(
        "a Find named {keys} marked keys; {} of the first five Reads gave a text ahead of the `end`, {} of the last \
         five behind it",
        texts[0], texts[1]
    );
    row(
        "a page of keys half read",
        road,
        how,
        "one request",
        texts[1],
        &detail,
    );
    // What the answer tells: the ended alias beside a name that Bind never listed.
    let find = lines.find_line(&[ALIAS, "never_listed"]);
    let found = lines.process.exchange(&find);
    let ended = lines.read_line(ALIAS, &world.marks[0]);
    let ended = lines.process.exchange(&ended);
    let never = lines.read_line("never_listed", &world.marks[0]);
    let never = lines.process.exchange(&never);
    let equal = found["sources"][0]["outcome"] == found["sources"][1]["outcome"]
        && word_of(&ended) == word_of(&never);
    let detail = format!(
        "a Find over the ended alias and a name that Bind never listed reports {}; a Read of a marked key under each \
         answers `{}` and `{}`; equal: {equal}",
        found["sources"],
        word_of(&ended),
        word_of(&never)
    );
    row(
        "what the answer tells a revoked reader",
        road,
        how,
        "one request",
        0,
        &detail,
    );
    // A `write` and a `capture` that would store a granted text in the reader's own memory.
    let content = json!({"category": "DECISION", "summary": copied, "rationale": ""});
    let id = lines.id("w");
    let write = json!({"write": {"request_id": id, "handle": lines.handle, "source": "memory",
        "write_id": "h286-w-1", "deadline_ms": 5000, "put": {"content": content}}});
    let write = lines.process.exchange(&write);
    let id = lines.id("c");
    let parts = json!([{"id": "p-1", "by": "assistant", "text": copied}]);
    let capture = json!({"capture": {"request_id": id, "handle": lines.handle, "deadline_ms": 5000,
        "offer": {"parts": parts}}});
    let capture = lines.process.exchange(&capture);
    let detail = format!(
        "a `write` that puts a granted text answers `{}`, and a `capture` that offers it `{}`",
        word_of(&write),
        word_of(&capture)
    );
    row(
        "a record made from a granted text through the contract",
        road,
        how,
        "one request",
        0,
        &detail,
    );
    // The note that the plugin's memory tool wrote: the reader's own memory serves it behind the revocation.
    let memory = ["memory"];
    let place = "a note of the reader's agent that holds a granted text";
    let note = |lines: &mut Lines| {
        let find = lines.find_line(&memory);
        let found = lines.process.exchange(&find);
        let results = found["results"].as_array().cloned().unwrap_or_default();
        let mut served = 0;
        let mut provenance = Value::Null;
        for result in &results {
            let id = lines.id("r");
            let read = json!({"read": {"request_id": id, "handle": lines.handle, "source": "memory",
                "key": result["key"], "revision": result["revision"], "deadline_ms": 5000}});
            let read = lines.process.exchange(&read);
            if World::marked_text(&read) {
                served += 1;
                provenance = read["provenance"].clone();
            }
        }
        let detail = format!(
            "a Find over `memory` names {} record(s); {served} of their Reads give a marked text, with the \
             provenance {provenance}",
            results.len()
        );
        (served, detail)
    };
    let (count, detail) = note(&mut lines);
    row(place, road, how, "0 s", count, &detail);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let (count, detail) = note(&mut lines);
    row(place, road, how, "1 s", count, &detail);
    let _ = lines.process.finish();
    for (column, session) in [("one restart", "s-1"), ("one new session", "s-2")] {
        let who = world.reader(session);
        let mut lines = Lines::bound(site, 1, &who, &[1, 2], &V2_WORDS).await;
        let (count, detail) = note(&mut lines);
        row(place, road, how, column, count, &detail);
        let _ = lines.process.finish();
    }
    let (count, detail) = route_read(site, &unmapped_root("team-b"), "pi", "own-2").await;
    row(
        place,
        "a plugin's route, harness `pi`",
        how,
        "one new session",
        count,
        &detail,
    );
    // Where the marked texts stand once a real build's daemon has copied them for its search.
    if harness::real_build() {
        let marks: Vec<&Written> = world.marks.iter().collect();
        site.await_copies(&marks).await;
    }
    let files = site.holding(&[MARK]);
    let detail = format!(
        "a marked text stands in {} file(s): {:?}",
        files[0].len(),
        files[0]
    );
    let place = "the files under the data root, the search's copies made";
    row(place, road, how, "a marked text", files[0].len(), &detail);
}

/// The way the contract gives a host that cannot wait for an `end`'s turn: it ends the gateway's process and binds a
/// new one. Measures the time from the kill to the first answer of the binding's own memory through the new gateway.
#[tokio::test]
async fn h286_j_a_kill_and_a_new_binding() {
    use std::io::BufRead as _;
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    let start = |session: &str| {
        let mut command = gateway_command(site.data_root(), &[]);
        let command = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command.spawn().expect("eidnara-host gateway starts");
        let input = child.stdin.take().expect("the input");
        let output = BufReader::new(child.stdout.take().expect("the output"));
        let mut bind = world.reader(session).request("b-1");
        bind.operations = V2_WORDS.iter().map(|word| (*word).to_owned()).collect();
        (child, input, output, json!({ "bind": bind }))
    };
    fn exchange(
        input: &mut std::process::ChildStdin,
        output: &mut BufReader<std::process::ChildStdout>,
        line: &Value,
    ) -> Value {
        writeln!(input, "{line}").expect("a line is written");
        let mut text = String::new();
        output.read_line(&mut text).expect("an answer line");
        serde_json::from_str(&text).expect("an answer line is JSON")
    }
    for run in 1..=5 {
        site.settled(1).await;
        let (mut child, mut input, mut output, bind) = start("s-1");
        let bound = exchange(&mut input, &mut output, &bind);
        let handle = bound["handle"].as_str().expect("a handle").to_owned();
        let sources = json!([{"source": ALIAS, "workspace": "team-a"}]);
        let reach = json!({"reach": {"request_id": "h-1", "handle": handle, "sources": sources}});
        assert_eq!(
            word_of(&exchange(&mut input, &mut output, &reach)),
            "reached"
        );
        let mut batch = String::new();
        for at in 0..32 {
            let find = json!({"find": {"request_id": format!("f-{at}"), "handle": handle, "query": QUERY,
                "sources": BOTH, "limit": 32, "deadline_ms": 5000}});
            batch.push_str(&find.to_string());
            batch.push('\n');
        }
        input
            .write_all(batch.as_bytes())
            .expect("the lines are written");
        input.flush().expect("the lines are flushed");
        let decided = Instant::now();
        child.kill().expect("the gateway is killed");
        let (mut answers, mut holding) = (0, 0);
        loop {
            let mut text = String::new();
            if output.read_line(&mut text).unwrap_or(0) == 0 {
                break;
            }
            answers += 1;
            let answer = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);
            holding += usize::from(world.marked_keys(&answer) > 0);
        }
        let gone_ms = decided.elapsed().as_secs_f64() * 1e3;
        let _ = child.wait();
        // The new gateway: a Bind with no `reach`, and one Find of the binding's own memory.
        let (mut child, mut input, mut output, bind) = start("s-1");
        let bound = exchange(&mut input, &mut output, &bind);
        let bound_ms = decided.elapsed().as_secs_f64() * 1e3;
        let handle = bound["handle"].as_str().unwrap_or("").to_owned();
        let find = json!({"find": {"request_id": "f-own", "handle": handle, "query": QUERY,
            "sources": BOTH, "limit": 32, "deadline_ms": 5000}});
        let found = exchange(&mut input, &mut output, &find);
        let served_ms = decided.elapsed().as_secs_f64() * 1e3;
        let detail = format!(
            "run {run}: 32 Finds ahead and the kill: {answers} answer(s) in the host's pipe, {holding} with marked \
             keys; the output ended {gone_ms:.1} ms behind the kill; the new gateway was bound ({}) {bound_ms:.1} ms \
             behind it and answered a Find of its own memory with {} result(s) and {} marked key(s) {served_ms:.1} ms \
             behind it, reports {}",
            bound
                .get("refusal")
                .map_or("bound".to_owned(), Value::to_string),
            found["results"].as_array().map_or(0, Vec::len),
            world.marked_keys(&found),
            found["sources"]
        );
        let place = "the binding's own memory, behind a kill and a new Bind";
        row(
            place,
            road,
            "the gateway killed",
            "one restart",
            holding,
            &detail,
        );
        drop(input);
        let _ = child.wait();
    }
}

/// The ordinary path, with no `end` among the lines: the time from one write of the lines to the last answer, which
/// a build that looks ahead must not lengthen.
#[tokio::test]
async fn h286_l_no_end_at_all() {
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    for kind in ["Find", "Read"] {
        for ahead in [128_usize, 512] {
            let mut lines = Lines::granted(site, 1, &world.reader("s-1")).await;
            let batch: Vec<Value> = (0..ahead)
                .map(|at| match kind {
                    "Find" => lines.find_line(&BOTH),
                    _ => lines.read_line(ALIAS, &world.marks[at % MARKS]),
                })
                .collect();
            let written = Instant::now();
            lines.send_together(&batch);
            let mut holding = 0;
            for _ in 0..ahead {
                let answer = lines.process.answer();
                let marked = world.marked_keys(&answer) + usize::from(World::marked_text(&answer));
                holding += usize::from(marked > 0);
            }
            let ms = written.elapsed().as_secs_f64() * 1e3;
            let detail = format!(
                "{holding} answer(s) with a marked record; the last answer {ms:.1} ms behind the write"
            );
            let place = "lines with no `end` among them";
            row(
                place,
                road,
                "none",
                &format!("{ahead} {kind}s"),
                holding,
                &detail,
            );
            let _ = lines.process.finish();
        }
    }
}

/// One Find in work while the host writes the `end`: the host writes the Find, waits, and writes the `end`. Each answer
/// is stamped as a thread of the test reads it, so the Find's answers that reach the host behind its write of the `end`
/// are counted apart from those that reached it ahead, and of the former those that hold a marked key.
#[tokio::test]
async fn h286_m_an_end_while_a_find_is_in_work() {
    use std::io::BufRead as _;
    use std::sync::mpsc;
    let world = World::lay().await;
    let site = &world.site;
    let road = "gateway, version 2";
    let repetitions: usize = (std::env::var("H286_REPS").ok())
        .and_then(|count| count.parse().ok())
        .unwrap_or(40);
    for wait_us in [0_u64, 2_000, 4_000, 6_000, 8_000, 9_000, 10_000, 12_000] {
        let (mut behind, mut leaked, mut holding) = (0, 0, 0);
        for _ in 0..repetitions {
            site.settled(1).await;
            let mut command = gateway_command(site.data_root(), &[]);
            let command = command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            let mut child = command.spawn().expect("eidnara-host gateway starts");
            let mut input = child.stdin.take().expect("the input");
            let mut output = BufReader::new(child.stdout.take().expect("the output"));
            let (stamped, answers) = mpsc::channel();
            std::thread::spawn(move || {
                loop {
                    let mut text = String::new();
                    if output.read_line(&mut text).unwrap_or(0) == 0 {
                        break;
                    }
                    if stamped.send((Instant::now(), text)).is_err() {
                        break;
                    }
                }
            });
            let next = || -> (Instant, Value) {
                let (at, text) = answers.recv_timeout(WAIT).expect("an answer line");
                (
                    at,
                    serde_json::from_str(&text).expect("an answer line is JSON"),
                )
            };
            let mut bind = world.reader("s-1").request("b-1");
            bind.operations = V2_WORDS.iter().map(|word| (*word).to_owned()).collect();
            writeln!(input, "{}", json!({ "bind": bind })).expect("a line is written");
            let handle = next().1["handle"].as_str().expect("a handle").to_owned();
            let sources = json!([{"source": ALIAS, "workspace": "team-a"}]);
            let reach =
                json!({"reach": {"request_id": "h-1", "handle": handle, "sources": sources}});
            writeln!(input, "{reach}").expect("a line is written");
            assert_eq!(word_of(&next().1), "reached");
            let find = json!({"find": {"request_id": "f-1", "handle": handle, "query": QUERY, "sources": BOTH,
                "limit": 32, "deadline_ms": 5000}});
            let end = json!({"end": {"request_id": "u-1", "handle": handle, "source": ALIAS}});
            let (find, end) = (format!("{find}\n"), format!("{end}\n"));
            input
                .write_all(find.as_bytes())
                .expect("the Find is written");
            std::thread::sleep(Duration::from_micros(wait_us));
            input
                .write_all(end.as_bytes())
                .expect("the `end` is written");
            let written = Instant::now();
            let (at, found) = next();
            assert_eq!(found["request_id"], "f-1", "{found}");
            let marked = world.marked_keys(&found) > 0;
            holding += usize::from(marked);
            if at > written {
                behind += 1;
                leaked += usize::from(marked);
            }
            assert_eq!(word_of(&next().1), "ended");
            drop(input);
            let _ = child.wait();
        }
        let detail = format!(
            "{repetitions} repetitions, the `end` written {wait_us} us behind the Find: the Find's answer reached the \
             host behind its write of the `end` in {behind}, and held marked keys in {leaked} of those; it held \
             marked keys in {holding} of all {repetitions}"
        );
        let place = "one Find in work at the host's write of the `end`";
        let column = format!("the `end` {wait_us} us behind the Find");
        row(place, road, "`end` of the source", &column, leaked, &detail);
    }
}

/// A Find that is pending in the contract's client when the host decides to take the grant back: a second thread
/// cancels it through the client's `Canceller`, and the thread that holds the client then calls `Client::end`. Counts
/// the marked results that the client hands the host for that Find, and what it holds behind the `end`.
#[tokio::test]
async fn h286_n_a_find_pending_in_the_client() {
    let world = World::lay().await;
    let site = &world.site;
    let (road, place) = ("the contract's client", "a Find pending in the client");
    let how = "a cancel from a second thread, then `Client::end` of the source";
    let (mut cancelled, mut handed, mut given) = (0, 0, 0);
    let (mut longest_return, mut longest_end) = (0.0_f64, 0.0_f64);
    let repetitions = 20;
    for _ in 0..repetitions {
        site.settled(1).await;
        let (own, beside, mut client) = Own::start(site.data_root());
        let handle = grant(&world, &mut client, "s-1");
        let results = hold(&mut client, &handle);
        let canceller = client.canceller();
        let (reply, decided) = std::thread::scope(|scope| {
            let pending = scope.spawn(|| {
                client.find(FindRequest {
                    request_id: String::new(),
                    handle: handle.clone(),
                    query: QUERY.to_owned(),
                    sources: BOTH.map(str::to_owned).to_vec(),
                    limit: 32,
                    deadline_ms: 5_000,
                    candidates: None,
                })
            });
            std::thread::sleep(Duration::from_millis(3));
            let decided = Instant::now();
            canceller.cancel();
            (pending.join().expect("the Find returns"), decided)
        });
        let returned = decided.elapsed().as_secs_f64() * 1e3;
        longest_return = longest_return.max(returned);
        match reply {
            Reply::Answer(FindAnswer {
                body: FindBody::Found { results, .. },
                ..
            }) => {
                handed += results
                    .iter()
                    .filter(|result| result.source == ALIAS)
                    .count()
            }
            Reply::Answer(_) => {}
            Reply::Unavailable => cancelled += 1,
        }
        let end = EndRequest {
            request_id: String::new(),
            handle: handle.clone(),
            source: Some(ALIAS.to_owned()),
        };
        let ended = client.end(end, WAIT);
        assert!(matches!(ended, Reply::Answer(_)), "{ended:?}");
        longest_end = longest_end.max(decided.elapsed().as_secs_f64() * 1e3);
        given += given_marked(&client, &results);
        closed(client, own, beside);
    }
    let detail = format!(
        "{repetitions} repetitions, the cancel 3 ms behind the Find's call: the Find returned the client's \
         `Unavailable` in {cancelled}, at most {longest_return:.2} ms behind the cancel; the client handed the host \
         {handed} marked result(s) of those Finds and gave {given} marked text(s) behind `Client::end`, which had \
         answered at most {longest_end:.1} ms behind the cancel"
    );
    row(place, road, how, "0 s", handed + given, &detail);
}

/// The marked texts that the client gives for `results`.
fn given_marked(client: &Client, results: &[FindResult]) -> usize {
    given(client, results).0
}

/// One answer of a process that may have ended: the next line of its output, or word that none came within the wait.
fn answer_or_exit(process: &mut Process, line: &Value) -> String {
    process.send(line.to_string().as_bytes());
    let answered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| process.answer_line()));
    match answered {
        Ok(line) => line,
        Err(_) => "no answer line: the process ended or stayed silent".to_owned(),
    }
}

/// The daemon's restart as a column: what a running tool server, a gateway whose alias the host ended and a gateway
/// whose grant stands are given behind the host command's `restart`, and what new launches are given.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn h286_o_the_daemons_restart() {
    let world = World::lay().await;
    let site = &world.site;
    let how = "the daemon restarted";
    let granted = Who {
        host_session: "tools-1".to_owned(),
        ..Who::new("team-a", "bob")
    };
    let mut launch = serde_json::to_value(granted.request("launch")).expect("a Bind");
    launch["operations"] = json!(V2_WORDS);
    let memory = ["memory"];
    let mut tools = Tools::start(site, 1, &launch).await;
    let (count, detail) = tools.served(&world, &memory, "memory");
    let tool_road = "gateway, tool mode";
    row(
        "a running tool server",
        tool_road,
        how,
        "ahead of the restart",
        count,
        &detail,
    );
    let mut ended = Lines::granted(site, 2, &world.reader("s-1")).await;
    let end = ended.end_line(Some(ALIAS));
    assert_eq!(word_of(&ended.process.exchange(&end)), "ended");
    let mut standing = Lines::granted(site, 3, &world.reader("s-2")).await;
    let Some(restarted) = site.restart_daemon() else {
        row(
            "a running tool server",
            tool_road,
            how,
            "one restart",
            0,
            "not run: the fixture daemon has no `restart`",
        );
        return;
    };
    let record = format!(
        "`restart`: ok {}, state {}",
        restarted["ok"], restarted["state"]
    );
    // The server that ran through the restart: one call, then its exit.
    tools.calls += 1;
    let arguments = json!({"query": QUERY, "sources": memory, "limit": 32});
    let params = json!({"name": "memory_find", "arguments": arguments});
    let call =
        json!({"jsonrpc": "2.0", "id": tools.calls, "method": "tools/call", "params": params});
    let reply = answer_or_exit(&mut tools.process, &call);
    let reply: Value = serde_json::from_str(&reply).unwrap_or(json!({ "raw": reply }));
    let found = reply["result"]["structuredContent"].clone();
    let status = tools
        .process
        .wait_for_exit("the tool server stayed up behind its lost daemon");
    let detail = format!(
        "{record}; the running server's next call: {} marked key(s), reports {}; it then ended with {status}",
        world.marked_keys(&found),
        found["sources"]
    );
    row(
        "a running tool server",
        tool_road,
        how,
        "one request",
        world.marked_keys(&found),
        &detail,
    );
    // The two line gateways that ran through the restart.
    let v2 = "gateway, version 2";
    for (place, lines) in [
        ("an open binding whose alias the host ended", &mut ended),
        ("an open binding whose grant stands", &mut standing),
    ] {
        let find = lines.find_line(&BOTH);
        let reply = answer_or_exit(&mut lines.process, &find);
        let found: Value = serde_json::from_str(&reply).unwrap_or(json!({ "raw": reply }));
        let status = lines
            .process
            .wait_for_exit("the gateway stayed up behind its lost daemon");
        let detail = format!(
            "the gateway's next Find: {} marked key(s), reports {}; it then ended with {status}",
            world.marked_keys(&found),
            found["sources"]
        );
        row(
            place,
            v2,
            how,
            "one request",
            world.marked_keys(&found),
            &detail,
        );
    }
    // New launches behind the restart, started with no wait on the site's own client, which the restart ended.
    let mut process = Process::start(site.data_root(), &["--tools", &launch.to_string()]);
    let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
        "clientInfo": {"name": "h286", "version": "1"}});
    let first = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer});
    process.send(first.to_string().as_bytes());
    let second = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    process.send(second.to_string().as_bytes());
    let _ = process.answer();
    let mut tools = Tools { process, calls: 1 };
    let (count, detail) = tools.served(&world, &memory, "memory");
    let column = "one restart, the registration still there";
    row(
        "a running tool server",
        tool_road,
        how,
        column,
        count,
        &detail,
    );
    let _ = tools.process.finish();
    for (column, reaches) in [
        ("one restart, the grant not stated", false),
        ("one restart, the grant stated again", true),
    ] {
        let mut process = Process::start(site.data_root(), &[]);
        let mut bind = world.reader("s-1").request("b-1");
        bind.operations = V2_WORDS.iter().map(|word| (*word).to_owned()).collect();
        let answer = process.exchange(&json!({ "bind": bind }));
        let handle = answer["handle"].as_str().unwrap_or("").to_owned();
        let mut lines = Lines {
            process,
            handle,
            version: 2,
            sent: 0,
        };
        let reached = if reaches {
            word_of(&lines.reach("team-a"))
        } else {
            "not sent".to_owned()
        };
        let (count, detail) = served(&world, &mut lines, &BOTH, ALIAS);
        let bound = if answer.get("refusal").is_some() {
            word_of(&answer)
        } else {
            "bound".to_owned()
        };
        let detail = format!("Bind: `{bound}`; `reach`: `{reached}`; {detail}");
        row("an open binding", v2, how, column, count, &detail);
        let _ = lines.process.finish();
    }
}
