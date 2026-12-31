//! A lower tester for the portable contract's client rules on time and on a provider that fails.
//!
//! `timed-tester run <out dir> <label> [--jobs N] [--only <text>] [--five] [--version-2] -- <program> [<argument>...]` starts the client
//! program once for each schedule, as `ThroughProgram` of `portable-conformance` starts it: with a gateway command
//! behind the program's own arguments. That command is this binary, `timed-tester gateway <spec file>`, which reads
//! the program's request lines and plays one schedule of a provider's behaviour in time: answers inside the deadline,
//! inside the client's grace and behind it, lines a client discards, and the end of its output. The tester stands in
//! the caller's place, writes a Bind and three requests of one operation on the program's standard input, and holds
//! each answer line and its time to a model of the contract's client rules.
//!
//! The model (times in milliseconds from the first request's hand-off; `docs/portable-contract.md`, "Client rules"):
//! a Find or a Read with deadline `D1` is answered by the first line under its own request id that the gateway writes
//! before `D1 + GRACE`; every other line is discarded; with no such line the client answers `unavailable` itself at
//! `D1 + GRACE`; once the gateway's output has ended, a pending request and every later one are answered
//! `unavailable`; a line that the gateway wrote ahead of its end is delivered, also a last line with no line feed;
//! a line ends at its line feed, so what the gateway writes behind half a line is part of that line; a line of more
//! than 16,777,216 bytes with its line feed is discarded; the deadline counts from the hand-off of the request's line,
//! whether or not the write of it has ended; and no request id stands on two lines to one gateway process.
//! The program writes one answer line for each request line and no other line.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The deadline of the request under test, and of the two behind it.
const D1: u64 = 300;
const D2: u64 = 600;
/// The contract's grace of a client behind a deadline.
const GRACE: u64 = 250;
/// The three instants at which the scripted gateway acts on the first request: inside its deadline, inside the
/// grace, and behind the grace.
const SLOTS: [(&str, u64); 3] = [("E", 100), ("G", 400), ("L", 800)];
/// How long the gateway waits before it answers the second request.
const A2: u64 = 150;
/// The third request is written no earlier than this, behind every instant of the schedule.
const T3: u64 = 1300;
/// How far ahead of and behind its instant an answer may come and still count as on time.
const AHEAD: u64 = 60;
const BEHIND: u64 = 150;
/// The contract's line bound.
const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;
/// A smallest set of schedules that fails each of the eleven planted faults of `planted/`, as `summarize.sh` found it.
const FIVE: [&str; 5] = [
    "find:E.-,G.H,L.AEOF",
    "find:E.-,G.NOLF",
    "bind:unoffered-version",
    "find:line-one-over-the-bound",
    "find:read-late-900",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = match args.get(1).map(String::as_str) {
        Some("gateway") if args.len() == 3 => gateway(Path::new(&args[2])),
        Some("run") => run(&args[2..]),
        Some("list") => {
            for schedule in schedules(args.iter().any(|arg| arg == "--version-2")) {
                println!("{}", schedule.name);
            }
            0
        }
        _ => {
            eprintln!(
                "usage: timed-tester run <out dir> <label> [--jobs N] [--only <text>] [--five] [--version-2] -- <program> [<argument>...]\n       timed-tester list [--version-2]\n       timed-tester gateway <spec file>"
            );
            2
        }
    };
    std::process::exit(code);
}

// ---------------------------------------------------------------------------------------------------------------
// The scripted gateway.

/// The answer line of a request that fits it, under `id` or the request's own id, with `mark` in the place that the
/// contract leaves to the provider: a bound answer's handle, a found result's key, and the key of a `changed`.
fn fitting(request: &Value, mark: &str, id: Option<&str>) -> Value {
    let Some((operation, body)) = request.as_object().and_then(|object| object.iter().next())
    else {
        return json!({"refusal": "malformed_request"});
    };
    let id = id.map_or_else(|| body["request_id"].clone(), Value::from);
    match operation.as_str() {
        // A Bind that offers version 2 is bound at it, and its capabilities list `write` for `memory`.
        "bind"
            if body["versions"]
                .as_array()
                .is_some_and(|offer| offer.contains(&json!(2))) =>
        {
            json!({
                "request_id": id, "version": 2, "handle": format!("h-{mark}"),
                "capabilities": [
                    {"source": "memory", "operations": ["find", "read", "write"]},
                    {"source": "host_records", "operations": ["find"], "candidates": true},
                ],
                "scope": {"workspace": body["workspace"], "principal": body["principal"]},
            })
        }
        "bind" => json!({
            "request_id": id, "version": 1, "handle": format!("h-{mark}"),
            "capabilities": [
                {"source": "memory", "operations": ["find", "read"]},
                {"source": "host_records", "operations": ["find"], "candidates": true},
            ],
            "scope": {"workspace": body["workspace"], "principal": body["principal"]},
        }),
        "find" => {
            let sources = body["sources"].as_array().cloned().unwrap_or_default();
            let reports: Vec<Value> = (sources.iter())
                .map(|source| json!({"source": source, "outcome": "complete", "freshness": "current"}))
                .collect();
            json!({
                "request_id": id,
                "results": [{"source": sources.first(), "key": format!("m-{mark}"), "revision": 1}],
                "sources": reports,
            })
        }
        "read" => json!({
            "request_id": id, "outcome": "changed", "key": format!("m-{mark}"),
            "revision": body["revision"].as_u64().unwrap_or(0) + 1,
        }),
        // A `put` of version 2: a new key and its first revision.
        "write" => json!({
            "request_id": id, "outcome": "written", "key": format!("m-{mark}"), "revision": 1,
        }),
        _ => json!({"request_id": id, "refusal": "malformed_request"}),
    }
}

/// The bytes that one action of a schedule writes, and whether the gateway ends behind them.
fn written(action: &Value, request: &Value, earlier: &[Value]) -> (Vec<u8>, bool) {
    let mark = action["mark"].as_str().unwrap_or("x");
    let line = |value: Value| [value.to_string().into_bytes(), b"\n".to_vec()].concat();
    match action["do"].as_str().unwrap_or("") {
        "answer" => (line(fitting(request, mark, None)), false),
        "unknown_id" => (line(fitting(request, mark, Some("zz-never-sent"))), false),
        // An answer that fits an earlier request, under that request's id, which is pending no longer.
        "earlier" => {
            let of = action["of"].as_u64().unwrap_or(0) as usize;
            let earlier = earlier.get(of).cloned().unwrap_or(Value::Null);
            (line(fitting(&earlier, mark, None)), false)
        }
        "noid" => (b"{\"refusal\":\"malformed_request\"}\n".to_vec(), false),
        "junk" => (b"this is no JSON\n".to_vec(), false),
        "nonutf8" => (b"\xff\xfe{\"request_id\":\"x\"}\n".to_vec(), false),
        // A fitting answer in two writes: its first half with no line feed, and the rest with the line feed.
        kind @ ("half" | "rest") => {
            let text = line(fitting(request, mark, None));
            let (half, rest) = text.split_at(text.len() / 2);
            (
                if kind == "half" {
                    half.to_vec()
                } else {
                    rest.to_vec()
                },
                false,
            )
        }
        "eof" => (Vec::new(), true),
        "answer_eof" => (line(fitting(request, mark, None)), true),
        "answer_nolf" => (fitting(request, mark, None).to_string().into_bytes(), true),
        // A fitting answer on a line over the line bound: white space, which JSON allows, ahead of its last brace.
        "long" => {
            let mut text = fitting(request, mark, None).to_string().into_bytes();
            let brace = text.pop().unwrap_or(b'}');
            text.resize(text.len() + MAX_LINE_BYTES + 16, b' ');
            text.extend_from_slice(&[brace, b'\n']);
            (text, false)
        }
        // A fitting answer whose line holds `total` bytes with its line feed: white space, which JSON allows, ahead
        // of its last brace. The line bound takes a line of 16,777,216 bytes with its line feed and none longer.
        "padded" => {
            let mut text = fitting(request, mark, None).to_string().into_bytes();
            let brace = text.pop().unwrap_or(b'}');
            let total = action["total"].as_u64().unwrap_or(0) as usize;
            text.resize(total.saturating_sub(2).max(text.len()), b' ');
            text.extend_from_slice(&[brace, b'\n']);
            (text, false)
        }
        "unoffered" => {
            let mut answer = fitting(request, mark, None);
            answer["version"] = json!(7);
            (line(answer), false)
        }
        "refusal" => {
            let id = request
                .as_object()
                .and_then(|object| object.values().next());
            let id = id.map_or(Value::Null, |body| body["request_id"].clone());
            (
                line(json!({"request_id": id, "refusal": action["word"]})),
                false,
            )
        }
        _ => (Vec::new(), false),
    }
}

/// The name that the tester gave a request: `bind` for a Bind, the last word of a Find's query and what follows
/// `k-` in a Read's key.
fn tag(request: &Value) -> String {
    let Some((operation, body)) = request.as_object().and_then(|object| object.iter().next())
    else {
        return String::new();
    };
    let text = |name: &str| body[name].as_str().unwrap_or("").to_owned();
    match operation.as_str() {
        "bind" => "bind".to_owned(),
        "find" => text("query").rsplit(' ').next().unwrap_or("").to_owned(),
        "read" => text("key").trim_start_matches("k-").to_owned(),
        "write" => {
            let summary = body["put"]["content"]["summary"].as_str().unwrap_or("");
            summary.rsplit(' ').next().unwrap_or("").to_owned()
        }
        _ => String::new(),
    }
}

/// Serves one schedule: `steps` lists, under a request's tag, what the gateway does behind that request's line, each
/// action at its `at` milliseconds from the line's receipt. A line under no listed tag is answered at once. With
/// `read_late` the gateway reads no line behind the Bind's until that many milliseconds from the Bind's receipt, and
/// with `end_unread` it ends at that instant with what follows the Bind unread. The log takes one line for each
/// request line: its number, its instant and its text.
fn gateway(spec: &Path) -> i32 {
    let Some(spec) = std::fs::read(spec)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    else {
        eprintln!("timed-tester gateway: the spec file does not read");
        return 2;
    };
    let mut log = spec["log"].as_str().and_then(|path| {
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .ok()
    });
    let started = Instant::now();
    let output = Arc::new(Mutex::new(std::io::stdout()));
    let mut earlier: Vec<Value> = Vec::new();
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = Vec::new();
        match input.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let received = Instant::now();
        let request: Value = serde_json::from_slice(&line).unwrap_or(Value::Null);
        if let Some(log) = log.as_mut() {
            let text: String = String::from_utf8_lossy(&line).chars().take(300).collect();
            let id = request
                .as_object()
                .and_then(|object| object.values().next())
                .map_or(Value::Null, |body| body["request_id"].clone());
            let entry = json!({"n": earlier.len(), "ms": started.elapsed().as_millis() as u64, "process": std::process::id(), "id": id, "bytes": line.len(), "line": text.trim_end()});
            let _ = writeln!(log, "{entry}");
        }
        let prompt = json!([{"at": 0, "do": "answer", "mark": "extra"}]);
        let tag = tag(&request);
        let actions = spec["steps"].get(&tag).cloned().unwrap_or(prompt);
        for action in actions.as_array().cloned().unwrap_or_default() {
            let (bytes, ends) = written(&action, &request, &earlier);
            let at = received + Duration::from_millis(action["at"].as_u64().unwrap_or(0));
            let output = Arc::clone(&output);
            std::thread::spawn(move || {
                std::thread::sleep(at.saturating_duration_since(Instant::now()));
                let mut output = output
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let _ = output.write_all(&bytes).and_then(|()| output.flush());
                if ends {
                    // The lock is held, so no later action writes behind the end.
                    std::process::exit(1);
                }
            });
        }
        earlier.push(request);
        if tag == "bind" {
            if let Some(end) = spec["end_unread"].as_u64() {
                std::thread::sleep(
                    (received + Duration::from_millis(end))
                        .saturating_duration_since(Instant::now()),
                );
                let _guard = output.lock();
                std::process::exit(1);
            }
            if let Some(late) = spec["read_late"].as_u64() {
                std::thread::sleep(
                    (received + Duration::from_millis(late))
                        .saturating_duration_since(Instant::now()),
                );
            }
        }
    }
    // The end of the input: a gateway exits with 0, and what it had yet to write goes unwritten.
    let _guard = output.lock();
    0
}

// ---------------------------------------------------------------------------------------------------------------
// The schedules and the model.

#[derive(Clone)]
enum BindWant {
    /// A bound answer whose handle carries this mark.
    Bound(&'static str),
    /// No line, and the program ends: its client took no binding.
    NoLine,
    Refusal(&'static str),
}

#[derive(Clone)]
struct Schedule {
    name: String,
    operation: &'static str,
    /// What the gateway does behind the Bind, and what the caller is then owed.
    bind: Value,
    bind_want: BindWant,
    /// What the gateway does behind the first request.
    first: Value,
    /// Where it is not 0, the gateway reads no line behind the Bind's until this many milliseconds from the Bind's
    /// receipt, and the first request is a Find too long for the pipe to take whole, so the client's write of it
    /// waits.
    read_late: u64,
    /// Where it is not 0, the gateway ends at this instant with the first request unread.
    end_unread: u64,
}

#[derive(Debug, Clone, PartialEq)]
enum Want {
    Answer(String),
    Unavailable,
}

/// What the model owes one request: the answer, and the window of its time from the request's hand-off.
#[derive(Debug, Clone)]
struct Owed {
    want: Want,
    from: u64,
    until: u64,
    /// The gateway's output had ended when the request was handed over.
    behind_the_end: bool,
}

/// The actions behind the first request in the order of their instants.
fn in_time(first: &Value) -> Vec<Value> {
    let mut actions = first.as_array().cloned().unwrap_or_default();
    actions.sort_by_key(|action| action["at"].as_u64().unwrap_or(0));
    actions
}

/// One whole line on the way to the client: its instant and, where it is a fitting answer, the number of the request
/// that it answers and its mark.
type Reached = (u64, Option<(usize, String)>);

/// What the gateway's writes amount to on the way to the client, by the schedule and by the instants at which the
/// second and the third request were handed over: each whole line with its instant, a fitting answer as the request
/// it answers and its mark and every other line as `None`, and the instant at which the output ended. A line that
/// follows half a line makes one line with it, which a client discards, unless it is that half's own rest.
fn reaching(schedule: &Schedule, sent: &[u64]) -> (Vec<Reached>, Option<u64>) {
    if schedule.end_unread > 0 {
        return (Vec::new(), Some(schedule.end_unread));
    }
    // A gateway that reads late takes each line at the later of its hand-off and the instant from which it reads.
    let late = schedule.read_late;
    let mut writes: Vec<(u64, usize, Value)> = (in_time(&schedule.first).into_iter())
        .map(|action| (late + action["at"].as_u64().unwrap_or(0), 0, action))
        .collect();
    for (request, (delay, mark)) in [(A2, "r2"), (0, "r3")].into_iter().enumerate() {
        if let Some(sent) = sent.get(request + 1) {
            let written = (*sent).max(late) + delay;
            writes.push((written, request + 1, action(written, "answer", mark)));
        }
    }
    writes.sort_by_key(|(at, _, _)| *at);
    let (mut lines, mut ended) = (Vec::new(), None);
    // How many halves of a line stand unended ahead of the next write.
    let mut halves = 0;
    for (at, request, action) in writes {
        let fits = Some((request, action["mark"].as_str().unwrap_or("x").to_owned()));
        match action["do"].as_str().unwrap_or("") {
            "half" => halves += 1,
            "rest" => {
                lines.push((at, fits.filter(|_| halves == 1)));
                halves = 0;
            }
            "answer" => {
                lines.push((at, fits.filter(|_| halves == 0)));
                halves = 0;
            }
            // A line at the bound is one as any other, 100 ms allowed for its way; a longer one is discarded.
            "padded" => {
                let within = action["total"].as_u64().unwrap_or(0) as usize <= MAX_LINE_BYTES;
                lines.push((at + 100, fits.filter(|_| halves == 0 && within)));
                halves = 0;
            }
            "answer_eof" => {
                lines.push((at, fits.filter(|_| halves == 0)));
                ended = Some(at);
            }
            // A last line with no line feed is read as any other; behind half a line it is one cut short.
            "answer_nolf" => {
                lines.extend(fits.filter(|_| halves == 0).map(|fits| (at, Some(fits))));
                ended = Some(at);
            }
            "eof" => ended = Some(at),
            _ => {
                lines.push((at, None));
                halves = 0;
            }
        }
        if ended.is_some() {
            break;
        }
    }
    (lines, ended)
}

/// What the request numbered `request`, handed over at `sent[request]` with `deadline`, is owed: the first fitting
/// line under its id ahead of its deadline and the grace; the client's `unavailable` once the output has ended, at
/// once where it ended ahead of the request; and else the client's own `unavailable` at the deadline and the grace.
/// `None` where an instant on which the answer rests stands within 30 ms of another, so that their order is open.
fn owed(schedule: &Schedule, sent: &[u64], request: usize, deadline: u64) -> Option<Owed> {
    let (lines, ended) = reaching(schedule, sent);
    let at = sent[request];
    let own = at + deadline + GRACE;
    // A later request's answer is written at an instant of the run's own, which may fall beside one of the schedule's.
    let turning = |action: &Value| {
        matches!(
            action["do"].as_str(),
            Some("half" | "rest" | "eof" | "answer_eof" | "answer_nolf")
        )
    };
    let beside = (1..=request).any(|later| {
        let written = sent[later].max(schedule.read_late) + if later == 1 { A2 } else { 0 };
        (in_time(&schedule.first).iter()).any(|action| {
            let at = schedule.read_late + action["at"].as_u64().unwrap_or(0);
            turning(action) && at.abs_diff(written) < 30
        })
    });
    let fitting = (lines.iter()).find_map(|(line, fits)| {
        fits.as_ref()
            .filter(|(of, _)| *of == request && *line < own)
            .map(|(_, mark)| (*line, mark.clone()))
    });
    let near_own = |instant: u64| instant.abs_diff(own) < 30;
    if beside
        || lines.iter().any(|(line, fits)| {
            fits.as_ref().is_some_and(|(of, _)| *of == request) && near_own(*line)
        })
    {
        return None;
    }
    let late = deadline + GRACE + BEHIND;
    // A line at the line bound holds 16 MiB, and a client takes a while of its own to read it: the answer on it
    // counts as on time where the client hands it on at any instant up to its own `unavailable`.
    let long = (in_time(&schedule.first).iter()).any(|action| action["do"] == "padded");
    Some(match (fitting, ended) {
        // The end stands ahead of the request, or within 30 ms of its hand-off, where the gateway counts its instants
        // from a receipt a little ahead of the tester's hand-off: the answer that ended the request before it came
        // with that end.
        (_, Some(end)) if end <= at + 30 => Owed {
            want: Want::Unavailable,
            from: 0,
            until: late,
            behind_the_end: true,
        },
        (Some((line, mark)), _) => Owed {
            want: Want::Answer(mark),
            from: (line - at).saturating_sub(AHEAD),
            until: if long && request == 0 {
                late
            } else {
                line - at + BEHIND
            },
            behind_the_end: false,
        },
        (None, Some(end)) if end < own => Owed {
            want: Want::Unavailable,
            from: (end - at).saturating_sub(AHEAD),
            until: late,
            behind_the_end: false,
        },
        (None, _) => Owed {
            want: Want::Unavailable,
            from: deadline + GRACE - AHEAD,
            until: late,
            behind_the_end: false,
        },
    })
}

fn action(at: u64, kind: &str, mark: &str) -> Value {
    json!({"at": at, "do": kind, "mark": mark})
}

/// Every schedule: for each operation, each choice of one event or none at each of the three instants, where an
/// event that ends the output is the last, and the schedules written by hand below.
fn schedules(version_2: bool) -> Vec<Schedule> {
    let free = ["-", "A", "U", "N", "J", "X", "H", "R"];
    let last = ["EOF", "AEOF", "NOLF"];
    let event = |slot: usize, letter: &str| -> Option<Value> {
        let (name, at) = SLOTS[slot];
        let mark = format!("r1{}", name.to_lowercase());
        match letter {
            "A" => Some(action(at, "answer", &mark)),
            "U" => Some(action(at, "unknown_id", "u")),
            "N" => Some(action(at, "noid", "")),
            "J" => Some(action(at, "junk", "")),
            "X" => Some(action(at, "nonutf8", "")),
            // Half a fitting answer with no line feed, and the rest of that answer with its line feed.
            "H" => Some(action(at, "half", "r1s")),
            "R" => Some(action(at, "rest", "r1s")),
            "EOF" => Some(action(at, "eof", "")),
            "AEOF" => Some(action(at, "answer_eof", &mark)),
            "NOLF" => Some(action(at, "answer_nolf", &mark)),
            _ => None,
        }
    };
    let prompt = json!([action(0, "answer", "b")]);
    let mut all = Vec::new();
    // The schedules of `write`, a `put` of version 2, are run where the caller asks for them: the program is then a
    // client of version 2, which the contract crate's own client is not.
    for operation in ["find", "read", "write"] {
        if operation == "write" && !version_2 {
            continue;
        }
        let mut letters: Vec<Vec<&str>> = Vec::new();
        for e in free.iter().chain(&last) {
            if last.contains(e) {
                letters.push(vec![e]);
                continue;
            }
            for g in free.iter().chain(&last) {
                if last.contains(g) {
                    letters.push(vec![e, g]);
                    continue;
                }
                for l in free.iter().chain(&last) {
                    letters.push(vec![e, g, l]);
                }
            }
        }
        for letters in letters {
            let name: Vec<String> = (letters.iter().enumerate())
                .map(|(slot, letter)| format!("{}.{letter}", SLOTS[slot].0))
                .collect();
            let first: Vec<Value> = (letters.iter().enumerate())
                .filter_map(|(slot, letter)| event(slot, letter))
                .collect();
            all.push(Schedule {
                name: format!("{operation}:{}", name.join(",")),
                operation,
                bind: prompt.clone(),
                bind_want: BindWant::Bound("b"),
                first: Value::Array(first),
                read_late: 0,
                end_unread: 0,
            });
        }
        let by_hand = [
            (
                "line-at-the-bound",
                json!([{"at": 0, "do": "padded", "total": MAX_LINE_BYTES, "mark": "bound"}]),
            ),
            (
                "line-one-over-the-bound",
                json!([{"at": 0, "do": "padded", "total": MAX_LINE_BYTES + 1, "mark": "over"}]),
            ),
            ("long-alone", json!([action(100, "long", "long")])),
            (
                "long-then-answer",
                json!([action(100, "long", "long"), action(400, "answer", "r1g")]),
            ),
            (
                "answer-twice",
                json!([action(100, "answer", "r1e"), action(101, "answer", "dup")]),
            ),
            (
                "unknown-id-then-answer",
                json!([action(100, "unknown_id", "u"), action(105, "answer", "r1e")]),
            ),
            (
                "bind-answer-again",
                json!([{"at": 100, "do": "earlier", "of": 0, "mark": "old"}, action(400, "answer", "r1g")]),
            ),
            (
                "every-discard-then-answer",
                json!([
                    action(100, "noid", ""),
                    action(100, "junk", ""),
                    action(100, "nonutf8", ""),
                    action(100, "unknown_id", "u"),
                    action(110, "answer", "r1e")
                ]),
            ),
        ];
        for (name, first) in by_hand {
            all.push(Schedule {
                name: format!("{operation}:{name}"),
                operation,
                bind: prompt.clone(),
                bind_want: BindWant::Bound("b"),
                first,
                read_late: 0,
                end_unread: 0,
            });
        }
    }
    // A gateway that reads the first request late, or not at all: the client's write of that request waits, and its
    // deadline counts from the hand-off all the same.
    for (name, read_late, end_unread) in [
        ("find:read-late-150", 150, 0),
        ("find:read-late-450", 450, 0),
        ("find:read-late-900", 900, 0),
        ("find:unread-end-400", 0, 400),
    ] {
        all.push(Schedule {
            name: name.to_owned(),
            operation: "find",
            bind: prompt.clone(),
            bind_want: BindWant::Bound("b"),
            first: json!([action(0, "answer", "r1e")]),
            read_late,
            end_unread,
        });
    }
    let binds = [
        (
            "bind:discards-then-bound",
            json!([
                action(0, "junk", ""),
                action(0, "noid", ""),
                action(0, "unknown_id", "wrong"),
                action(200, "answer", "right")
            ]),
            BindWant::Bound("right"),
        ),
        (
            "bind:unoffered-version",
            json!([action(0, "unoffered", "seven")]),
            BindWant::NoLine,
        ),
        (
            "bind:end-of-output",
            json!([action(0, "eof", "")]),
            BindWant::NoLine,
        ),
        (
            "bind:refused",
            json!([{"at": 0, "do": "refusal", "word": "daemon_busy"}]),
            BindWant::Refusal("daemon_busy"),
        ),
    ];
    for (name, bind, bind_want) in binds {
        all.push(Schedule {
            name: name.to_owned(),
            operation: "find",
            bind,
            bind_want,
            first: json!([action(100, "answer", "r1e")]),
            read_late: 0,
            end_unread: 0,
        });
    }
    all
}

// ---------------------------------------------------------------------------------------------------------------
// The caller's side: one schedule against one program.

#[derive(Debug, Clone, PartialEq)]
enum Got {
    Answer(String),
    Unavailable,
    Refusal(String),
    Other(String),
    /// No line within the wait.
    Nothing,
    /// The program's output ended.
    Ended,
}

/// What a line of the program says to the request `id`; `None` where the line is under another id.
fn read_line(line: &[u8], id: &str) -> Option<Got> {
    let text = String::from_utf8_lossy(line).trim_end().to_owned();
    let short = || crate::short(text.as_bytes());
    let Ok(Value::Object(answer)) = serde_json::from_slice::<Value>(line) else {
        return Some(Got::Other(short()));
    };
    if answer.get("request_id").and_then(Value::as_str) != Some(id) {
        return None;
    }
    if let Some(word) = answer.get("refusal").and_then(Value::as_str) {
        return Some(Got::Refusal(word.to_owned()));
    }
    let marked = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .and_then(|text| text.split_once('-'))
            .map(|(_, mark)| mark.to_owned())
    };
    if let Some(handle) = marked(answer.get("handle")) {
        return Some(Got::Answer(handle));
    }
    if let Some(reports) = answer.get("sources").and_then(Value::as_array) {
        let key = answer["results"]
            .get(0)
            .and_then(|result| marked(result.get("key")));
        let unavailable = reports
            .iter()
            .any(|report| report["outcome"] == "unavailable");
        return Some(match key {
            Some(mark) => Got::Answer(mark),
            None if unavailable => Got::Unavailable,
            None => Got::Other(short()),
        });
    }
    Some(match answer.get("outcome").and_then(Value::as_str) {
        Some("unavailable") => Got::Unavailable,
        Some("changed" | "written") => {
            marked(answer.get("key")).map_or_else(|| Got::Other(short()), Got::Answer)
        }
        _ => Got::Other(short()),
    })
}

/// One schedule's record: for the Bind and each request, what came and when, and what else the program did.
struct Trace {
    seen: Vec<(String, Got, u64)>,
    violations: Vec<String>,
    unsure: Vec<String>,
    exit: String,
    /// Whether the program ended, with no line, at a request handed over behind its gateway's end.
    ended_with_gateway: bool,
}

type Lines = mpsc::Receiver<Option<(Instant, Vec<u8>)>>;

/// The first 120 characters of a line for the table, on one line and with no tab.
fn short(line: &[u8]) -> String {
    (String::from_utf8_lossy(line).chars())
        .take(120)
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

/// Waits until `until` for a line under `id`. A line under another id is one the program should not have written.
fn awaited(
    lines: &Lines,
    id: &str,
    sent: Instant,
    until: Instant,
    extras: &mut Vec<String>,
) -> (Got, u64) {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        match lines.recv_timeout(left) {
            Ok(Some((at, line))) => match read_line(&line, id) {
                Some(got) => return (got, at.saturating_duration_since(sent).as_millis() as u64),
                None => extras.push(short(&line)),
            },
            Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                return (Got::Ended, sent.elapsed().as_millis() as u64);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return (Got::Nothing, sent.elapsed().as_millis() as u64);
            }
        }
    }
}

fn held(owed: &Owed, got: &Got, at: u64, name: &str) -> Option<String> {
    let said = |got: &Got| match got {
        Got::Answer(mark) => format!("the answer `{mark}`"),
        Got::Unavailable => "`unavailable`".to_owned(),
        Got::Refusal(word) => format!("the refusal `{word}`"),
        Got::Other(text) => format!("the line {text}"),
        Got::Nothing => "no line".to_owned(),
        Got::Ended => "the end of the program's output".to_owned(),
    };
    let wanted = match &owed.want {
        Want::Answer(mark) => Got::Answer(mark.clone()),
        Want::Unavailable => Got::Unavailable,
    };
    let window = format!("{} to {} ms", owed.from, owed.until);
    if *got != wanted {
        Some(format!(
            "{name}: owed {} at {window}, got {} at {at} ms",
            said(&wanted),
            said(got)
        ))
    } else if at < owed.from {
        Some(format!(
            "{name}: {} came early, at {at} ms, owed at {window}",
            said(got)
        ))
    } else if at > owed.until {
        Some(format!(
            "{name}: {} came late, at {at} ms, owed at {window}",
            said(got)
        ))
    } else {
        None
    }
}

/// The line of a request that carries `tag`, by which the gateway knows it: in a Find's query, in a Read's key and
/// in the summary of a `write`'s `put`.
/// A `long` Find carries candidates of `host_records` that make its line longer than a pipe takes whole.
fn request_line(
    operation: &str,
    id: &str,
    tag: &str,
    handle: &str,
    deadline: u64,
    long: bool,
) -> String {
    let request = if operation == "find" && long {
        let field = "x".repeat(3000);
        let candidates: Vec<Value> = (0..48)
            .map(|n| json!({"source": "host_records", "key": format!("c-{n}"), "revision": 1, "fields": [field]}))
            .collect();
        json!({"find": {"request_id": id, "handle": handle, "query": format!("h461 {tag}"), "sources": ["memory", "host_records"], "limit": 4, "deadline_ms": deadline, "candidates": candidates}})
    } else if operation == "find" {
        json!({"find": {"request_id": id, "handle": handle, "query": format!("h461 {tag}"), "sources": ["memory"], "limit": 4, "deadline_ms": deadline}})
    } else if operation == "write" {
        json!({"write": {"request_id": id, "handle": handle, "source": "memory", "write_id": format!("w-{tag}"), "deadline_ms": deadline,
            "put": {"content": {"category": "note", "summary": format!("h461 {tag}"), "rationale": ""}}}})
    } else {
        json!({"read": {"request_id": id, "handle": handle, "source": "memory", "key": format!("k-{tag}"), "revision": 3, "deadline_ms": deadline}})
    };
    format!("{request}\n")
}

fn shown(got: &Got, at: u64) -> String {
    let word = match got {
        Got::Answer(mark) => format!("answer:{mark}"),
        Got::Unavailable => "unavailable".to_owned(),
        Got::Refusal(word) => format!("refusal:{word}"),
        Got::Other(_) => "other".to_owned(),
        Got::Nothing => "nothing".to_owned(),
        Got::Ended => "ended".to_owned(),
    };
    format!("{word}@{at}")
}

/// Plays `schedule` against `program` in the scratch directory `dir`, which holds the gateway's spec and log.
fn play(program: &[String], schedule: &Schedule, dir: &Path) -> Trace {
    use std::os::unix::process::CommandExt as _;
    let mut trace = Trace {
        seen: Vec::new(),
        violations: Vec::new(),
        unsure: Vec::new(),
        exit: String::new(),
        ended_with_gateway: false,
    };
    let _ = std::fs::remove_dir_all(dir);
    let made = std::fs::create_dir_all(dir);
    let spec = dir.join("spec.json");
    let steps = json!({
        "bind": schedule.bind,
        "r1": schedule.first,
        "r2": [action(A2, "answer", "r2")],
        "r3": [action(0, "answer", "r3")],
    });
    let mut text = json!({"log": dir.join("gateway.log"), "steps": steps});
    if schedule.read_late > 0 {
        text["read_late"] = json!(schedule.read_late);
    }
    if schedule.end_unread > 0 {
        text["end_unread"] = json!(schedule.end_unread);
    }
    let text = text.to_string();
    let me = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("timed-tester"));
    let errors = std::fs::File::create(dir.join("stderr.log"));
    let (Ok(()), Ok(()), Ok(errors)) = (made, std::fs::write(&spec, text), errors) else {
        trace
            .violations
            .push("tester: the scratch directory could not be written".to_owned());
        return trace;
    };
    let mut command = Command::new(&program[0]);
    command
        .args(&program[1..])
        .arg(me)
        .arg("gateway")
        .arg(&spec);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(errors)
        .process_group(0);
    let Ok(mut child) = command.spawn() else {
        trace
            .violations
            .push("tester: the program did not start".to_owned());
        return trace;
    };
    let mut input = child.stdin.take();
    let output = child.stdout.take();
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        let Some(output) = output else { return };
        let mut reader = BufReader::new(output);
        loop {
            let mut line = Vec::new();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if sender.send(Some((Instant::now(), line))).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = sender.send(None);
    });
    let mut extras = Vec::new();
    let mut write = |line: String| -> Instant {
        if let Some(input) = input.as_mut() {
            let _ = input
                .write_all(line.as_bytes())
                .and_then(|()| input.flush());
        }
        Instant::now()
    };
    let wait = |ms: u64| Duration::from_millis(ms);
    let (versions, operations) = if schedule.operation == "write" {
        (json!([2]), json!(["find", "read", "write"]))
    } else {
        (json!([1]), json!(["find", "read"]))
    };
    let bind = json!({"bind": {"request_id": "b-1", "versions": versions, "workspace": "ws-h461", "principal": "p-h461",
        "host_session": "s-1", "sources": ["memory", "host_records"], "operations": operations}});
    let sent = write(format!("{bind}\n"));
    let (got, at) = awaited(&lines, "b-1", sent, sent + wait(8000), &mut extras);
    trace.seen.push(("bind".to_owned(), got.clone(), at));
    let handle = match (&schedule.bind_want, &got) {
        (BindWant::Bound(mark), Got::Answer(have)) if have == mark => Some(format!("h-{mark}")),
        (BindWant::NoLine, Got::Ended) => None,
        (BindWant::Refusal(word), Got::Refusal(have)) if have == word => None,
        (want, got) => {
            let owed = match want {
                BindWant::Bound(mark) => format!("the binding `{mark}`"),
                BindWant::NoLine => "no line and the program's end".to_owned(),
                BindWant::Refusal(word) => format!("the refusal `{word}`"),
            };
            trace
                .violations
                .push(format!("Bind: owed {owed}, got {}", shown(got, at)));
            None
        }
    };
    let mut hung = false;
    if let Some(handle) = handle {
        let operation = schedule.operation;
        let long = schedule.read_late > 0 || schedule.end_unread > 0;
        let t0 = write(request_line(operation, "r-1", "r1", &handle, D1, long));
        let mut sends = vec![0];
        let since = |instant: Instant| instant.saturating_duration_since(t0).as_millis() as u64;
        // Behind its gateway's end a program serves on, as the client rule has a client answer every later request
        // `unavailable`, or it has ended as a gateway ends, which is the other reading of the README's sentence on a
        // program in a gateway's place. The tester takes both and counts the second.
        let judged =
            |trace: &mut Trace, owed: Option<Owed>, got: &Got, at: u64, name: &str| match owed {
                Some(owed) if owed.behind_the_end && *got == Got::Ended => {
                    trace.ended_with_gateway = true;
                }
                Some(owed) => trace.violations.extend(held(&owed, got, at, name)),
                None => trace.unsure.push(name.to_owned()),
            };
        let owed_first = owed(schedule, &sends, 0, D1);
        let (got, at) = awaited(&lines, "r-1", t0, t0 + wait(D1 + GRACE + 3000), &mut extras);
        judged(&mut trace, owed_first, &got, at, "first");
        let answered = !matches!(got, Got::Nothing | Got::Ended);
        hung |= got == Got::Nothing;
        trace.seen.push(("first".to_owned(), got, at));
        if answered {
            let sent = write(request_line(operation, "r-2", "r2", &handle, D2, false));
            sends.push(since(sent));
            let owed_second = owed(schedule, &sends, 1, D2);
            let (got, at) = awaited(
                &lines,
                "r-2",
                sent,
                sent + wait(D2 + GRACE + 3000),
                &mut extras,
            );
            judged(&mut trace, owed_second, &got, at, "second");
            let answered = !matches!(got, Got::Nothing | Got::Ended);
            hung |= got == Got::Nothing;
            trace.seen.push(("second".to_owned(), got, at));
            if answered {
                std::thread::sleep((t0 + wait(T3)).saturating_duration_since(Instant::now()));
                let sent = write(request_line(operation, "r-3", "r3", &handle, D2, false));
                sends.push(since(sent));
                let owed_third = owed(schedule, &sends, 2, D2);
                let (got, at) = awaited(
                    &lines,
                    "r-3",
                    sent,
                    sent + wait(D2 + GRACE + 3000),
                    &mut extras,
                );
                judged(&mut trace, owed_third, &got, at, "third");
                hung |= got == Got::Nothing;
                trace.seen.push(("third".to_owned(), got, at));
            }
        }
    }
    // The end of the program's input: it ends its gateway and exits within 10 seconds, with no further line. A
    // program that owes a request its line past the tester's wait is held to that alone and gets 1 s to end.
    drop(input.take());
    let closed = Instant::now();
    let until = closed + wait(if hung { 1000 } else { 10_000 });
    while let Ok(Some((_, line))) =
        lines.recv_timeout(until.saturating_duration_since(Instant::now()))
    {
        extras.push(short(&line));
    }
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < until => std::thread::sleep(wait(2)),
            _ => break None,
        }
    };
    match status {
        Some(status) => {
            trace.exit = format!(
                "{}@{}",
                status
                    .code()
                    .map_or("signal".to_owned(), |code| code.to_string()),
                closed.elapsed().as_millis()
            )
        }
        None => {
            // The child is not reaped yet, so its id still names the group that this tester made for it.
            let _ = Command::new("kill")
                .args(["-9", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.wait();
            trace.exit = "none".to_owned();
            if !hung {
                trace.violations.push(
                    "end: the program did not end within 10 s of the end of its input".to_owned(),
                );
            }
        }
    }
    if let Some(first) = extras.first() {
        trace.violations.push(format!(
            "extra: {} line(s) that answer no request, the first: {first}",
            extras.len()
        ));
    }
    // The contract: "A request id ... is never reused by a client within one gateway process". The gateway's log
    // holds the id of each line that a gateway process read.
    if let Ok(log) = std::fs::read_to_string(dir.join("gateway.log")) {
        let mut written: BTreeMap<(u64, String), usize> = BTreeMap::new();
        for entry in (log.lines()).filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if let Some(id) = entry["id"].as_str() {
                let process = entry["process"].as_u64().unwrap_or(0);
                *written.entry((process, id.to_owned())).or_default() += 1;
            }
        }
        if let Some(((_, id), count)) = written.iter().find(|(_, count)| **count > 1) {
            trace.violations.push(format!(
                "ids: the request id `{id}` stands on {count} lines to one gateway process"
            ));
        }
    }
    trace
}

// ---------------------------------------------------------------------------------------------------------------
// The run over every schedule.

fn run(args: &[String]) -> i32 {
    let split = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let (own, program) = (&args[..split], args.get(split + 1..).unwrap_or_default());
    let (Some(out), Some(label), false) = (own.first(), own.get(1), program.is_empty()) else {
        eprintln!(
            "timed-tester run: an out directory, a label and a program behind `--` are needed"
        );
        return 2;
    };
    let option = |name: &str| {
        own.iter()
            .position(|arg| arg == name)
            .and_then(|at| own.get(at + 1))
    };
    let jobs: usize = option("--jobs")
        .and_then(|jobs| jobs.parse().ok())
        .unwrap_or(32);
    let only = option("--only").cloned().unwrap_or_default();
    // `--five` runs the five schedules that, in the seat's run of record, fail every planted fault between them.
    let five = own.iter().any(|arg| arg == "--five");
    let all: Vec<Schedule> = schedules(own.iter().any(|arg| arg == "--version-2"))
        .into_iter()
        .filter(|schedule| schedule.name.contains(&only))
        .filter(|schedule| !five || FIVE.contains(&schedule.name.as_str()))
        .collect();
    let out = PathBuf::from(out);
    let work = out.join(format!("work-{label}"));
    let _ = std::fs::create_dir_all(&work);
    let started = Instant::now();
    let next = AtomicUsize::new(0);
    let traces: Mutex<BTreeMap<usize, Trace>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs.max(1) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::SeqCst);
                    let Some(schedule) = all.get(at) else { break };
                    let trace = play(program, schedule, &work.join(at.to_string()));
                    traces
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .insert(at, trace);
                }
            });
        }
    });
    let mut traces = traces
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // A schedule that failed runs once more, beside half as many others: it fails where it fails both times.
    let mut unsteady = Vec::new();
    let failing: Vec<usize> = (traces.iter())
        .filter(|(_, trace)| !trace.violations.is_empty())
        .map(|(at, _)| *at)
        .collect();
    let next = AtomicUsize::new(0);
    let again: Mutex<Vec<(usize, Trace)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..(jobs / 2).max(1) {
            scope.spawn(|| {
                while let Some(&at) = failing.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let trace = play(program, &all[at], &work.join(format!("{at}-again")));
                    again
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .push((at, trace));
                }
            });
        }
    });
    for (at, trace) in again
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
    {
        let _ = std::fs::remove_dir_all(work.join(format!("{at}-again")));
        if trace.violations.is_empty() {
            unsteady.push(at);
            traces.insert(at, trace);
        }
    }
    let mut table =
        String::from("schedule\tverdict\tbind\tfirst\tsecond\tthird\texit\tviolations\n");
    let (mut failed, mut unsure, mut ended) = (0, 0, 0);
    for (at, trace) in &traces {
        let cell = |name: &str| {
            (trace.seen.iter())
                .find(|(seen, _, _)| seen == name)
                .map_or("-".to_owned(), |(_, got, at)| shown(got, *at))
        };
        let verdict = match (trace.violations.is_empty(), unsteady.contains(at)) {
            (false, _) => "FAIL",
            (true, true) => "pass-on-retry",
            (true, false) => "pass",
        };
        failed += usize::from(!trace.violations.is_empty());
        unsure += trace.unsure.len();
        ended += usize::from(trace.ended_with_gateway);
        if trace.violations.is_empty() {
            let _ = std::fs::remove_dir_all(work.join(at.to_string()));
        }
        table += &format!(
            "{}\t{verdict}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            all[*at].name,
            cell("bind"),
            cell("first"),
            cell("second"),
            cell("third"),
            trace.exit,
            trace.violations.join(" | ")
        );
    }
    let _ = std::fs::write(out.join(format!("{label}.tsv")), &table);
    let _ = std::fs::remove_dir(&work);
    println!(
        "{label}: {} schedules, {} passed, {failed} failed, {} passed only on the second run, {unsure} later requests not judged, {ended} in which the program ended behind its gateway's end, {:.1} s",
        all.len(),
        all.len() - failed,
        unsteady.len(),
        started.elapsed().as_secs_f64()
    );
    for (at, trace) in traces
        .iter()
        .filter(|(_, trace)| !trace.violations.is_empty())
        .take(8)
    {
        println!("  {}: {}", all[*at].name, trace.violations.join(" | "));
    }
    i32::from(failed > 0)
}
