//! Outside seat h506 (lens use, word ergonomics; statement O1.3): what the gateway's log on standard error holds for
//! each cause behind the words `denied`, `unavailable`, `partial` and `complete`, read beside the answer line.
//!
//! Each case sends one line to a real `eidnara-host gateway` process over the fixture daemon, keeps the answer line as
//! the process wrote it, and pairs it with the `answered` line of the process's standard error by the request id. The
//! test prints one block a case and, at its end, the log lines with their request id and their two times taken out,
//! grouped by equal bytes: causes in one group read alike in the log. It holds the `cause` of each line to the word that
//! the case was made with ([`CAUSES`]), and a line of any other case to none.
//!
//! Run: `cargo test --locked -p daemon --test portable_gateway --all-features outside_h506 -- --nocapture`.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::Daemon;
use super::process::{place_marker, seeded, started};
use crate::support::gateway_process::{
    GatewayProcess as Process, bind, ended, find, handle_of, put, read, workspace_command,
};

/// A case behind its session: its name, its log line without id, times and data root, and its answer line.
type Row = (&'static str, String, String);

/// The gap that the contract's answer gives a Find's least report: that of its first `partial` report where no report
/// is `unavailable`, and none for every other answer.
fn gap_of(answer: &str) -> Value {
    let answer: Value = serde_json::from_str(answer).expect("an answer line is JSON");
    let reports = answer["sources"].as_array().cloned().unwrap_or_default();
    if reports
        .iter()
        .any(|report| report["outcome"] == "unavailable")
    {
        return Value::Null;
    }
    let partial = reports.iter().find(|report| report["outcome"] == "partial");
    partial.map_or(Value::Null, |report| report["gap"].clone())
}

/// One case: its name, the answer line as written, and the request id that finds its log line.
struct Case {
    name: &'static str,
    request_id: String,
    answer: String,
}

/// The cases of one gateway process and, once it has ended, its log.
#[derive(Default)]
struct Session {
    cases: Vec<Case>,
}

impl Session {
    /// Sends `request` and keeps its answer line under `name`.
    fn ask(&mut self, process: &mut Process, name: &'static str, request: &Value) -> Value {
        let operation = request.as_object().expect("a request object");
        let body = operation.values().next().expect("one member");
        let request_id = body["request_id"].as_str().expect("an id").to_owned();
        process.send(request.to_string().as_bytes());
        let answer = process.answer_line();
        let parsed: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
        self.cases.push(Case {
            name,
            request_id,
            answer,
        });
        parsed
    }

    /// Prints each case beside its log line and returns `(case, log line without id and times, answer line)`.
    fn report(self, title: &str, status: i32, stderr: &str) -> Vec<Row> {
        let mut by_id: BTreeMap<String, String> = BTreeMap::new();
        let mut others = Vec::new();
        for line in stderr.lines() {
            let note: Value = serde_json::from_str(line).unwrap_or(Value::Null);
            match note["request_id"].as_str() {
                Some(id) if note["event"] == "answered" => {
                    by_id.insert(id.to_owned(), line.to_owned());
                }
                _ => others.push(line.to_owned()),
            }
        }
        println!("\n=== session: {title} (exit status {status})");
        let mut stripped = Vec::new();
        for case in self.cases {
            let log = by_id.get(&case.request_id).cloned();
            println!("CASE   {}", case.name);
            println!("  ANSWER {}", case.answer);
            println!("  LOG    {}", log.as_deref().unwrap_or("(no line)"));
            if let Some(log) = log {
                let mut note: Value = serde_json::from_str(&log).expect("a JSON line");
                let members = note.as_object_mut().expect("an object");
                for member in ["request_id", "duration_us", "wait_us", "data_root"] {
                    members.remove(member);
                }
                stripped.push((case.name, note.to_string(), case.answer));
            }
        }
        for line in others {
            println!("OTHER  {line}");
        }
        stripped
    }
}

/// A Find of `sources` with the deadline `deadline_ms`.
fn find_of(
    request_id: &str,
    handle: &str,
    query: &str,
    sources: &[&str],
    deadline_ms: u64,
) -> Value {
    json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": sources,
        "limit": 8, "deadline_ms": deadline_ms}})
}

/// A Read of `source`.
fn read_of(request_id: &str, handle: &str, source: &str, key: &str) -> Value {
    json!({"read": {"request_id": request_id, "handle": handle, "source": source, "key": key,
        "revision": 1, "deadline_ms": 5000}})
}

/// A Bind of version `version` with `sources` and `operations`.
fn bind_of(
    request_id: &str,
    version: u64,
    workspace: &str,
    sources: &[&str],
    operations: &[&str],
) -> Value {
    json!({"bind": {"request_id": request_id, "versions": [version], "workspace": workspace, "principal": "p-1",
        "host_session": "s-1", "sources": sources, "operations": operations}})
}

const WORKSPACE: &str = "ws-h506";
const OTHER: &str = "ws-h506-other";

/// Version 1, the default scan bound: the causes of `denied`, a Find with no match and with one, the deadline, a line
/// that waited past its deadline and the grace, and the daemon's end.
async fn first_session(daemon: &mut Daemon, key: &str) -> Vec<Row> {
    let mut session = Session::default();
    let mut process = started(daemon, &[]).await;
    let p = &mut process;
    session.ask(
        p,
        "denied: a Find before Bind",
        &find("a01", "no-binding-yet", "harbor"),
    );
    session.ask(
        p,
        "denied: a Read before Bind",
        &read("a02", "no-binding-yet", key, 1),
    );
    let sources = ["memory", "team_notes"];
    let bound = session.ask(
        p,
        "bound",
        &bind_of("a-bind", 1, WORKSPACE, &sources, &["find", "read"]),
    );
    let handle = handle_of(&bound, "a-bind");
    let h = handle.as_str();
    session.ask(
        p,
        "denied: a Find under a handle of no binding",
        &find("a03", "another-handle", "harbor"),
    );
    session.ask(
        p,
        "denied: a Read under a handle of no binding",
        &read("a04", "another-handle", key, 1),
    );
    session.ask(
        p,
        "denied: a Read of a source that Bind did not list",
        &read_of("a05", h, "other_notes", key),
    );
    session.ask(
        p,
        "denied: a Read of a listed source that the build does not serve",
        &read_of("a06", h, "team_notes", key),
    );
    session.ask(
        p,
        "denied: a Find of that unserved source alone",
        &find_of("a07", h, "harbor", &["team_notes"], 5000),
    );
    session.ask(
        p,
        "complete beside denied: a Find of memory and the unserved source",
        &find_of("a08", h, "harbor", &sources, 5000),
    );
    session.ask(
        p,
        "no match: a Find whose term no record holds",
        &find("a09", h, "zebra"),
    );
    session.ask(
        p,
        "match: a Find whose term two records hold",
        &find("a10", h, "harbor"),
    );
    session.ask(
        p,
        "no term: a Find with an empty query",
        &find("a11", h, ""),
    );
    session.ask(
        p,
        "content: a Read of a found pair",
        &read("a12", h, key, 1),
    );
    session.ask(
        p,
        "missing: a Read of a key that never was",
        &read("a13", h, "no-such-key", 1),
    );
    session.ask(
        p,
        "a Find with a deadline of 1 ms",
        &find_of("a14", h, "harbor", &["memory"], 1),
    );

    // 900 Finds with a deadline of 1 ms in one write: a later one waits behind the earlier ones for more than its
    // deadline and the client's grace of 250 ms, and the gateway sheds it.
    let flood: Vec<String> = (0..900)
        .map(|n| find_of(&format!("a15-{n:03}"), h, "harbor", &["memory"], 1).to_string())
        .collect();
    process.send(flood.join("\n").as_bytes());
    let answers: Vec<String> = (0..900).map(|_| process.answer_line()).collect();
    for (name, wanted) in [
        ("first of 900 Finds written at once, deadline 1 ms", 0_usize),
        ("last of 900 Finds written at once, deadline 1 ms", 899),
    ] {
        session.cases.push(Case {
            name,
            request_id: format!("a15-{wanted:03}"),
            answer: answers[wanted].clone(),
        });
    }

    // A deadline that ends a Find behind its first page gives `partial`; which one does is this host's speed, so the
    // case tries 1 to 8 ms, ten Finds each, one line at a time, and keeps the first that answers `partial`, if any.
    'tried: for deadline_ms in 1..=8_u64 {
        for attempt in 0..10 {
            let id = format!("a17-{deadline_ms}-{attempt}");
            let request = find_of(&id, h, "harbor", &["memory"], deadline_ms);
            process.send(request.to_string().as_bytes());
            let answer = process.answer_line();
            if answer.contains("\"partial\"") {
                println!(
                    "\na deadline of {deadline_ms} ms ended a Find behind its first page at attempt {attempt}"
                );
                session.cases.push(Case {
                    name: "partial, deadline: a Find whose deadline ended behind its first page",
                    request_id: id,
                    answer,
                });
                break 'tried;
            }
        }
    }

    daemon.fixture.kill();
    session.ask(
        &mut process,
        "unavailable: the daemon ended under the binding",
        &find("a16", h, "harbor"),
    );
    process.wait_for_exit("the process waited for input behind the loss");
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    let waits: Vec<u64> = stderr
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|note| {
            note["request_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("a15-"))
        })
        .map(|note| note["wait_us"].as_u64().unwrap_or(0))
        .collect();
    let shed = waits.iter().filter(|wait| **wait > 251_000).count();
    let unavailable = answers
        .iter()
        .filter(|line| line.contains("\"unavailable\""))
        .count();
    let partial = answers
        .iter()
        .filter(|line| line.contains("\"partial\""))
        .count();
    let complete = answers
        .iter()
        .filter(|line| line.contains("\"complete\""))
        .count();
    println!(
        "\nthe 900 Finds: {unavailable} answered unavailable, {partial} partial, {complete} complete; \
         {shed} waited more than 251,000 us; the longest wait {} us",
        waits.iter().max().copied().unwrap_or(0)
    );
    session.report("version 1, default scan bound", status, &stderr)
}

/// Version 1 with `--scan-bound 1`: the scan bound's gap.
async fn bounded_session(daemon: &Daemon) -> Vec<Row> {
    let mut session = Session::default();
    let mut process = started(daemon, &["--scan-bound", "1"]).await;
    let bound = session.ask(&mut process, "bound", &bind("b-bind", WORKSPACE));
    let handle = handle_of(&bound, "b-bind");
    session.ask(
        &mut process,
        "partial, scan_bound: a Find whose term two records hold",
        &find("b01", &handle, "harbor"),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    session.report("version 1, --scan-bound 1", status, &stderr)
}

/// Version 1 on a daemon whose user file turns memory off: the binding reaches no memory.
async fn off_session(daemon: &Daemon, key: &str) -> Vec<Row> {
    let mut session = Session::default();
    let mut process = started(daemon, &[]).await;
    let bound = session.ask(
        &mut process,
        "bound while memory is off",
        &bind("c-bind", WORKSPACE),
    );
    let handle = handle_of(&bound, "c-bind");
    session.ask(
        &mut process,
        "memory off: a Find whose term two stored records hold",
        &find("c01", &handle, "harbor"),
    );
    session.ask(
        &mut process,
        "memory off: a Read of a stored pair",
        &read("c02", &handle, key, 1),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    session.report(
        "version 1, memory turned off in the user's file",
        status,
        &stderr,
    )
}

/// Version 2: an alias before its `reach`, behind it and behind its `end`, a source that takes candidates with none
/// sent, and a binding that an `end` ended.
async fn second_version_session(daemon: &Daemon, key: &str) -> Vec<Row> {
    let mut session = Session::default();
    let mut process = started(daemon, &[]).await;
    let p = &mut process;
    let sources = ["memory", "shared_a", "host_records"];
    let operations = ["find", "read", "reach", "end"];
    let bound = session.ask(
        p,
        "bound, version 2",
        &bind_of("d-bind", 2, WORKSPACE, &sources, &operations),
    );
    let handle = handle_of(&bound, "d-bind");
    let h = handle.as_str();
    session.ask(
        p,
        "denied: a Find of an alias that no reach has mapped yet",
        &find_of("d01", h, "harbor", &["shared_a"], 5000),
    );
    let reach = json!({"reach": {"request_id": "d02", "handle": h,
        "sources": [{"source": "shared_a", "workspace": OTHER}]}});
    session.ask(p, "reached", &reach);
    session.ask(
        p,
        "match: a Find of the mapped alias",
        &find_of("d03", h, "harbor", &["shared_a"], 5000),
    );
    session.ask(
        p,
        "ended: an end of the alias",
        &json!({"end": {"request_id": "d04", "handle": h, "source": "shared_a"}}),
    );
    session.ask(
        p,
        "denied: a Find of the ended alias",
        &find_of("d05", h, "harbor", &["shared_a"], 5000),
    );
    session.ask(
        p,
        "unavailable: a Find of host_records with no candidates member",
        &find_of("d06", h, "harbor", &["host_records"], 5000),
    );
    session.ask(
        p,
        "match beside unavailable: a Find of memory and host_records with no candidates member",
        &find_of("d07", h, "harbor", &["memory", "host_records"], 5000),
    );
    session.ask(
        p,
        "denied: a Read of host_records",
        &read_of("d08", h, "host_records", key),
    );
    session.ask(
        p,
        "ended: an end of the whole binding",
        &json!({"end": {"request_id": "d09", "handle": h}}),
    );
    session.ask(
        p,
        "denied: a Find on the ended binding",
        &find_of("d10", h, "harbor", &["memory"], 5000),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    session.report("version 2", status, &stderr)
}

/// The key of the first of two memories that hold the term `harbor`, and one more in [`OTHER`].
async fn seed(daemon: &Daemon) -> String {
    place_marker(daemon);
    let first = seeded(daemon, &put(WORKSPACE, "opens", "the harbor opens at six")).await;
    seeded(
        daemon,
        &put(WORKSPACE, "closes", "the harbor closes at nine"),
    )
    .await;
    seeded(
        daemon,
        &put(OTHER, "ferry", "the harbor ferry leaves at noon"),
    )
    .await;
    first["object_id"]
        .as_str()
        .expect("an object id")
        .to_owned()
}

const DESK: &str = "ws-h506-desk";

/// A `write` of the form `put` under the write id `write_id`.
fn put_of(request_id: &str, handle: &str, source: &str, write_id: &str) -> Value {
    json!({"write": {"request_id": request_id, "handle": handle, "source": source, "write_id": write_id,
        "deadline_ms": 5000,
        "put": {"content": {"category": "FACT", "summary": "the desk lamp is green", "rationale": ""}}}})
}

/// Runs `eidnara-host workspace <act>` on [`DESK`] and returns its status.
async fn desk(daemon: &Daemon, act: &str) -> i32 {
    daemon.await_live_connections(2).await;
    let args = ["--workspace", DESK, "--operator", "operator-h506"];
    let (status, _, _) = ended(workspace_command(daemon.fixture.root(), act, &args));
    status
}

/// Version 2 with `write`: the causes that the contract folds into the `denied` of a `write`, and what a Find and a
/// Read answer once the workspace is archived. `off` is a daemon whose user file turns memory off.
async fn write_session(daemon: &Daemon, off: &Daemon) -> Vec<Row> {
    let mut rows = Vec::new();
    let with_write = ["find", "read", "write"];

    let mut session = Session::default();
    let mut process = started(daemon, &[]).await;
    let p = &mut process;
    let bound = session.ask(
        p,
        "bound, version 2, write listed",
        &bind_of("w-bind", 2, DESK, &["memory"], &with_write),
    );
    let handle = handle_of(&bound, "w-bind");
    let h = handle.as_str();
    let written = session.ask(p, "written: a put", &put_of("w01", h, "memory", "wid-1"));
    let key = written["key"].as_str().expect("a written key").to_owned();
    session.ask(
        p,
        "denied: a put of host_records",
        &put_of("w02", h, "host_records", "wid-2"),
    );
    assert_eq!(desk(daemon, "archive").await, 0, "the archive");
    session.ask(
        p,
        "denied: a put to an archived workspace",
        &put_of("w03", h, "memory", "wid-3"),
    );
    session.ask(
        p,
        "archived: a Find whose term the written record holds",
        &find("w04", h, "lamp"),
    );
    session.ask(
        p,
        "archived: a Read of the written pair",
        &read("w05", h, &key, 1),
    );
    assert_eq!(desk(daemon, "restore").await, 0, "the restore");
    session.ask(
        p,
        "restored: a Find whose term the written record holds",
        &find("w06", h, "lamp"),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    rows.extend(session.report(
        "version 2 with write, an archive and a restore",
        status,
        &stderr,
    ));

    let mut session = Session::default();
    let mut process = started(daemon, &[]).await;
    let bound = session.ask(
        &mut process,
        "bound, version 2, write not listed",
        &bind_of("x-bind", 2, DESK, &["memory"], &["find", "read"]),
    );
    let handle = handle_of(&bound, "x-bind");
    session.ask(
        &mut process,
        "denied: a put on a binding whose Bind did not list write",
        &put_of("x01", &handle, "memory", "wid-4"),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    rows.extend(session.report("version 2 without write", status, &stderr));

    let mut session = Session::default();
    let mut process = started(off, &[]).await;
    let bound = session.ask(
        &mut process,
        "bound while memory is off, version 2, write listed",
        &bind_of("y-bind", 2, DESK, &["memory"], &with_write),
    );
    let handle = handle_of(&bound, "y-bind");
    session.ask(
        &mut process,
        "denied: a put on a binding made while memory is off",
        &put_of("y01", &handle, "memory", "wid-5"),
    );
    let (status, left, stderr) = process.finish();
    assert!(left.is_empty(), "{left:?}");
    rows.extend(session.report(
        "version 2 with write, memory turned off in the user's file",
        status,
        &stderr,
    ));
    rows
}

/// The `cause` that the log line of each case holds: the word of the state the case was made in. A case that is not
/// listed holds none.
const CAUSES: [(&str, &str); 21] = [
    ("denied: a Find before Bind", "no_binding"),
    ("denied: a Read before Bind", "no_binding"),
    (
        "denied: a Find under a handle of no binding",
        "unknown_handle",
    ),
    (
        "denied: a Read under a handle of no binding",
        "unknown_handle",
    ),
    (
        "denied: a Read of a source that Bind did not list",
        "source_not_listed",
    ),
    (
        "denied: a Read of a listed source that the build does not serve",
        "source_not_served",
    ),
    (
        "denied: a Find of that unserved source alone",
        "source_not_served",
    ),
    (
        "denied: a Find of an alias that no reach has mapped yet",
        "source_not_reached",
    ),
    ("denied: a Find of the ended alias", "source_not_listed"),
    ("denied: a Read of host_records", "source_not_served"),
    ("denied: a Find on the ended binding", "binding_ended"),
    ("denied: a put of host_records", "source_not_listed"),
    (
        "denied: a put to an archived workspace",
        "memory_not_served",
    ),
    (
        "denied: a put on a binding whose Bind did not list write",
        "operation_not_allowed",
    ),
    (
        "denied: a put on a binding made while memory is off",
        "memory_not_served",
    ),
    ("a Find with a deadline of 1 ms", "budget_spent"),
    (
        "first of 900 Finds written at once, deadline 1 ms",
        "budget_spent",
    ),
    ("last of 900 Finds written at once, deadline 1 ms", "shed"),
    (
        "unavailable: the daemon ended under the binding",
        "daemon_lost",
    ),
    (
        "unavailable: a Find of host_records with no candidates member",
        "no_candidates",
    ),
    (
        "match beside unavailable: a Find of memory and host_records with no candidates member",
        "no_candidates",
    ),
];

#[tokio::test]
async fn outside_h506_the_log_line_of_each_cause() {
    let mut rows = Vec::new();
    let mut daemon = Daemon::start().await;
    let key = seed(&daemon).await;
    let off = Daemon::start_beside(Some(r#"{ "memory": { "enabled": false } }"#)).await;
    let off_key = seed(&off).await;
    rows.extend(bounded_session(&daemon).await);
    rows.extend(second_version_session(&daemon, &key).await);
    rows.extend(write_session(&daemon, &off).await);
    rows.extend(first_session(&mut daemon, &key).await);
    rows.extend(off_session(&off, &off_key).await);

    let mut groups: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
    for (name, line, _) in &rows {
        groups.entry(line.clone()).or_default().push(name);
    }
    println!(
        "\n=== the log lines without request id, times and data root, and the cases that share each"
    );
    for (line, names) in &groups {
        println!("LOG {line}   [{} cases]", names.len());
        for name in names {
            println!("    - {name}");
        }
    }
    println!(
        "\n{} distinct log lines over {} cases",
        groups.len(),
        rows.len()
    );
    for (name, line, answer) in &rows {
        let note: Value = serde_json::from_str(line).expect("a JSON line");
        let expected = CAUSES.iter().find(|(case, _)| case == name);
        let expected = expected.map_or(Value::Null, |(_, cause)| json!(cause));
        assert_eq!(
            note["cause"], expected,
            "the cause of the case {name:?}: {line}"
        );
        // The log's gap is the answer's: that of the least report, as the contract's answer line gives it. The case
        // made with `--scan-bound 1` over two records that hold the term is held to `scan_bound` by hand as well.
        let gap = gap_of(answer);
        if name.starts_with("partial, scan_bound") {
            assert_eq!(gap, json!("scan_bound"), "{answer}");
        }
        assert_eq!(note["gap"], gap, "the gap of the case {name:?}: {line}");
    }
}
