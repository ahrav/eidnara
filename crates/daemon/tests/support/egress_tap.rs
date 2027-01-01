//! A tap on what a test's parties write and are given: one event for each text that is written, each line that is sent
//! and each line or answer that comes back, in their order in the process. The isolation target keeps it where
//! `PORTABLE_ISOLATION_TAP` names a directory that stands, and writes one file a case there behind the case's last step.
//! A reader of the file looks for one party's text or key in the bytes that another party was given, over every byte
//! that the case's readers received and not over the answers alone that a probe compares.
//!
//! The events are the process's, so the file of a case holds that case alone where each test runs in a process of its
//! own, as under nextest. Unset, nothing is kept and nothing is written.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use serde_json::{Value, json};

/// The variable that names the directory of the tap's files.
pub const TAP_VARIABLE: &str = "PORTABLE_ISOLATION_TAP";

static EVENTS: Mutex<Vec<Value>> = Mutex::new(Vec::new());

/// The nanoseconds that [`note`] took, over all its calls: what the tap costs its case.
static SPENT_NS: AtomicU64 = AtomicU64::new(0);

/// The bytes that the events hold.
static KEPT_BYTES: AtomicU64 = AtomicU64::new(0);

fn directory() -> Option<&'static Path> {
    static NAMED: OnceLock<Option<PathBuf>> = OnceLock::new();
    let named = NAMED.get_or_init(|| {
        let named = std::env::var_os(TAP_VARIABLE).filter(|named| !named.is_empty());
        named.map(PathBuf::from)
    });
    named.as_deref()
}

/// Whether the tap keeps events in this process.
pub fn on() -> bool {
    directory().is_some()
}

/// A number that no other stream of this process has, for a channel whose ends have no process id.
pub fn stream() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!("s{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Keeps one event: its `kind` (`write`, `sent`, `received` or `probe`), the `channel` it passed, the `stream` that
/// tells one connection of the channel from another, the `party` as the caller knows it, and the `bytes`.
pub fn note(kind: &str, channel: &str, stream: &str, party: &Value, bytes: &str) {
    if !on() {
        return;
    }
    let started = Instant::now();
    let mut events = EVENTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let seq = events.len();
    events.push(json!({
        "seq": seq,
        "kind": kind,
        "channel": channel,
        "stream": stream,
        "party": party,
        "bytes": bytes,
    }));
    drop(events);
    KEPT_BYTES.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    let spent = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    SPENT_NS.fetch_add(spent, Ordering::Relaxed);
}

/// Writes the events kept so far as the new file `name` of the tap's directory, one line an event, with a last line
/// that holds what keeping them cost, and keeps none of them.
pub fn flush(name: &str) {
    let Some(directory) = directory() else {
        return;
    };
    let started = Instant::now();
    let mut events = EVENTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let events = std::mem::take(&mut *events);
    let file = std::fs::File::create_new(directory.join(name));
    let mut file = std::io::BufWriter::new(file.expect("the tap's file is new"));
    for event in &events {
        writeln!(file, "{event}").expect("an event of the tap is written");
    }
    let flush_ns = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    let cost = json!({
        "kind": "cost",
        "events": events.len(),
        "bytes": KEPT_BYTES.swap(0, Ordering::Relaxed),
        "note_ns": SPENT_NS.swap(0, Ordering::Relaxed),
        "flush_ns": flush_ns,
    });
    writeln!(file, "{cost}").expect("the tap's cost is written");
    file.flush().expect("the tap's file is whole");
}

/// The variable that names one class of what a party is given, `<channel>:<request>:<path>`, as the tap's reader
/// names it: a string's path, or an object's path with `+` behind it. The tap then hands the test a changed answer
/// wherever one of the class arrives: [`PLANTED`] stands behind the string, or in a new member of the object. The
/// event that the tap keeps holds the answer as it arrived. A case that passes with the plant has no assertion that
/// reads that string or that holds the object's members.
pub const PLANT_VARIABLE: &str = "PORTABLE_ISOLATION_PLANT";

/// The text that a plant puts where its class names.
pub const PLANTED: &str = "zz-planted the ferry to the far shore sails at noon";

/// How often the plant changed an answer in this process.
static PLANTS: AtomicU64 = AtomicU64::new(0);

/// The kind of each request line that a stream sent, by the stream and the request's id.
static ASKED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn plant() -> Option<&'static str> {
    static NAMED: OnceLock<Option<String>> = OnceLock::new();
    let named = NAMED.get_or_init(|| {
        let named = std::env::var(PLANT_VARIABLE).ok();
        named.filter(|named| !named.is_empty())
    });
    named.as_deref()
}

/// The variable that narrows a plant to the strings of its class that hold this value: a text, a key or a name that
/// crossed from one party to another there. A case that passes with it has no assertion on that crossing.
pub const PLANT_VALUE_VARIABLE: &str = "PORTABLE_ISOLATION_PLANT_VALUE";

fn plant_value() -> Option<&'static str> {
    static NAMED: OnceLock<Option<String>> = OnceLock::new();
    let named = NAMED.get_or_init(|| {
        let named = std::env::var(PLANT_VALUE_VARIABLE).ok();
        named.filter(|named| !named.is_empty())
    });
    named.as_deref()
}

/// The variable that has a plant with a value take the value out of each string that it would stand behind.
pub const PLANT_REMOVES_VARIABLE: &str = "PORTABLE_ISOLATION_PLANT_REMOVES";

fn plant_removes() -> bool {
    static NAMED: OnceLock<bool> = OnceLock::new();
    *NAMED.get_or_init(|| {
        std::env::var_os(PLANT_REMOVES_VARIABLE).is_some_and(|named| !named.is_empty())
    })
}

/// How often the plant changed an answer in this process, or `None` where no plant is named.
pub fn plants() -> Option<u64> {
    plant().map(|_| PLANTS.load(Ordering::Relaxed))
}

/// Changes `answer`, one of the class prefix `class` (`<channel>:<request>`), where the process's plant names a string
/// or an object of it, and says whether it did.
pub fn plant_in(class: &str, answer: &mut Value) -> bool {
    let Some(named) = plant() else {
        return false;
    };
    if outside_the_plants_stretch() {
        return false;
    }
    let Some(path) = named
        .strip_prefix(class)
        .and_then(|rest| rest.strip_prefix(':'))
    else {
        return false;
    };
    let planted = planted_at(answer, "", path);
    if planted {
        PLANTS.fetch_add(1, Ordering::Relaxed);
    }
    planted
}

fn planted_at(value: &mut Value, at: &str, wanted: &str) -> bool {
    match value {
        Value::String(text) if at == wanted => {
            // With a value named, the plant stands behind the strings of the class that hold it and no other.
            if plant_value().is_some_and(|held| !text.contains(held)) {
                return false;
            }
            // Where the plant removes, the value gives its place to a word of no party, and nothing is added: a case
            // that passes has no assertion that needs the value there.
            if let Some(held) = plant_value().filter(|_| plant_removes()) {
                *text = text.replace(held, "zz-removed");
                return true;
            }
            text.push(' ');
            text.push_str(PLANTED);
            true
        }
        Value::Array(items) => {
            let at = format!("{at}[]");
            let mut planted = false;
            for item in items {
                planted |= planted_at(item, &at, wanted);
            }
            planted
        }
        Value::Object(members) => {
            let mut planted = false;
            for (name, member) in members.iter_mut() {
                let at = if at.is_empty() {
                    name.clone()
                } else {
                    format!("{at}.{name}")
                };
                planted |= planted_at(member, &at, wanted);
            }
            if wanted.strip_suffix('+') == Some(at) {
                members.insert("zz_planted".to_owned(), Value::String(PLANTED.to_owned()));
                planted = true;
            }
            planted
        }
        _ => false,
    }
}

/// Keeps the request line `line` that the stream `stream` of `channel` sent, and its kind for the answer's class.
pub fn sent_line(channel: &str, stream: &str, line: &str) {
    if !on() && plant().is_none() {
        return;
    }
    note("sent", channel, stream, &Value::Null, line);
    if let Ok(Value::Object(request)) = serde_json::from_str::<Value>(line)
        && let Some((kind, body)) = request.iter().next()
    {
        let id = body
            .get("request_id")
            .map(Value::to_string)
            .unwrap_or_default();
        let mut asked = ASKED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        asked.push((format!("{stream}/{id}"), kind.clone()));
    }
}

/// Keeps the answer line `line` that the stream `stream` of `channel` was given, and returns what the test reads:
/// the line, or the line with the process's plant where its class names a part of it.
pub fn received_line(channel: &str, stream: &str, line: String) -> String {
    if !on() && plant().is_none() {
        return line;
    }
    let Ok(mut answer) = serde_json::from_str::<Value>(&line) else {
        note("received", channel, stream, &Value::Null, &line);
        return line;
    };
    let id = answer
        .get("request_id")
        .map(Value::to_string)
        .unwrap_or_default();
    let kind = {
        let asked = ASKED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let found = asked
            .iter()
            .rev()
            .find(|(key, _)| *key == format!("{stream}/{id}"));
        found.map_or_else(|| "?".to_owned(), |(_, kind)| kind.clone())
    };
    if plant_in(&format!("{channel}:{kind}"), &mut answer) {
        let changed = answer.to_string();
        let seen = if plant_seen() { &changed } else { &line };
        note("received", channel, stream, &Value::Null, seen);
        return changed;
    }
    note("received", channel, stream, &Value::Null, &line);
    line
}

/// Keeps the answer `answer` of the class prefix `class` that the stream `stream` of `party` was given, and changes it
/// where the process's plant names a part of it.
pub fn received_value(class: &str, stream: &str, party: &Value, answer: &mut Value) {
    if !on() && plant().is_none() {
        return;
    }
    let channel = class.split_once(':').map_or(class, |(channel, _)| channel);
    let arrived = answer.to_string();
    let planted = plant_in(class, answer);
    let seen = if planted && plant_seen() {
        answer.to_string()
    } else {
        arrived
    };
    note("received", channel, stream, party, &seen);
}

/// The variable that has the tap keep each changed answer as the test read it, and the plant's text as the text of a
/// party outside every case, so that the tap's reader sees the plant as a crossing: for a run that asks whether the
/// check of a case's crossings notices a plant that no probe does.
pub const PLANT_SEEN_VARIABLE: &str = "PORTABLE_ISOLATION_PLANT_SEEN";

/// Whether [`PLANT_SEEN_VARIABLE`] is set. The first call that finds it set keeps the plant's text as a foreign
/// party's, ahead of any answer that holds it.
fn plant_seen() -> bool {
    static SEEN: OnceLock<bool> = OnceLock::new();
    *SEEN.get_or_init(|| {
        let seen = std::env::var_os(PLANT_SEEN_VARIABLE).is_some_and(|seen| !seen.is_empty());
        if seen {
            let party = json!({"workspace": "zz-foreign", "principal": "zz-nobody"});
            let statement = json!({"put": "zz-planted", "summary": PLANTED, "rationale": "", "writer": "zz-nobody"});
            let said = json!({"statement": statement, "standing": "Authored", "written": null});
            note("write", "seed", "", &party, &said.to_string());
        }
        seen
    })
}

/// The standard error `log` of the stream `stream` as the test reads it: with the process's plant as a last line where
/// it names the log.
pub fn received_log(stream: &str, log: String) -> String {
    if plant() == Some("gateway_stderr:gateway_stderr:(text)") {
        PLANTS.fetch_add(1, Ordering::Relaxed);
        if plant_seen() {
            note("received", "gateway_stderr", stream, &Value::Null, PLANTED);
        }
        return format!("{log}{PLANTED}\n");
    }
    log
}

/// The classes of the crossings that the events kept so far show, by [`super::egress_crossings::crossings`].
pub fn crossings() -> std::collections::BTreeSet<String> {
    let events = EVENTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    super::egress_crossings::crossings(&events)
}

/// Writes `lines` as the new file `name` of the tap's directory, one a line.
pub fn list(name: &str, lines: &std::collections::BTreeSet<String>) {
    let Some(directory) = directory() else {
        return;
    };
    let file = std::fs::File::create_new(directory.join(name));
    let mut file = std::io::BufWriter::new(file.expect("the tap's list is new"));
    for line in lines {
        writeln!(file, "{line}").expect("a line of the tap's list is written");
    }
    file.flush().expect("the tap's list is whole");
}

/// The variable that narrows a plant to the answers that arrive while the probe named here is the last that reported,
/// or ahead of the first probe's report with the value `(none)`: the stretch of the case in which the next probe's
/// assertions run.
pub const PLANT_AFTER_VARIABLE: &str = "PORTABLE_ISOLATION_PLANT_AFTER";

/// The last probe that reported in this process.
static LAST_PROBE: Mutex<String> = Mutex::new(String::new());

/// Tells the tap that the probe `name` has reported.
pub fn probe_reported(name: &str) {
    let mut last = LAST_PROBE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    name.clone_into(&mut last);
}

/// Whether the process's plant is narrowed to another stretch of the case than the one that runs.
fn outside_the_plants_stretch() -> bool {
    static NAMED: OnceLock<Option<String>> = OnceLock::new();
    let named = NAMED.get_or_init(|| {
        let named = std::env::var(PLANT_AFTER_VARIABLE).ok();
        named.filter(|named| !named.is_empty())
    });
    let Some(after) = named else {
        return false;
    };
    let last = LAST_PROBE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let last = if last.is_empty() {
        "(none)"
    } else {
        last.as_str()
    };
    last != after
}

/// The tap's part at a gateway process, by the process's id: a request line that the process is sent.
pub fn gateway_sent(stream: &str, line: &str) {
    sent_line("gateway", stream, line);
}

/// An answer line that a gateway process wrote, as the test is to read it.
pub fn gateway_answered(stream: &str, line: String) -> String {
    received_line("gateway", stream, line)
}

/// A gateway process's standard error at its finish, as the test is to read it.
pub fn gateway_finished(stream: &str, log: String) -> String {
    received_log(stream, log)
}

/// A gateway process's whole standard error once the process has ended, kept as bytes that its host was given.
pub fn gateway_ended(stream: &str, log: &str) {
    note("received", "gateway_stderr", stream, &Value::Null, log);
}
