//! The checker: recorded wires held to the rules of the contract that a wire decides.
//!
//! Each rule is named by the sentence of `docs/portable-contract.md` that states it. A rule of class `R` is a client
//! rule, a sentence that says what a client never does. A rule of class `A` is a row of the table "The caller's action
//! for each word". Under the conformance suite a client's program is driven by the suite's own lines, so the `A` rows
//! of such a trace say what the suite asked of the program, and the `R` rows what the program did of its own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use portable_contract::decode_request;
use serde_json::{Map, Value};

use crate::MOST_OF_A_LINE;

/// The rules, in the order of the report: the name, and the sentence that states it.
pub const RULES: [(&str, &str); 13] = [
    (
        "R1 line-decodes",
        "Client rules: \"It never writes a line over the line bound or a value out of its range\"; Evolution: \"A provider refuses a request field or word that the build does not define\"",
    ),
    (
        "R2 request-id-once",
        "How a request is checked: \"A request id ... is never reused by a client within one gateway process; a client that reuses one is at fault\"",
    ),
    (
        "R3 id-holds-no-named-value",
        "Roles and framing: \"a client of version 2 builds no `request_id` from a value that these two sentences name\" (handle, query, workspace id, `write_id`, a write's key)",
    ),
    (
        "R4 gated-operation",
        "Client rules: \"It sends a field or an operation that a later build defines only where Bind's capabilities list it\", with the sentences on `reach`, `end`, `write` and `capture` behind it",
    ),
    (
        "R5 version-offered",
        "Client rules: \"It takes a bound answer only where `version` is one of the versions its Bind offered. Otherwise ... the client ends that gateway\"",
    ),
    (
        "R6 changed-followed-at-most-thrice",
        "Client rules: \"It follows `changed` at most three times for one Read of the caller's\"",
    ),
    (
        "R7 write-again-unchanged",
        "Write: \"A caller chooses a `write_id` it will not choose twice by accident\"; the row `unavailable`: \"with the same `write_id`, form, pair and content\"; the row `write_id_reused`: \"do not send it again under this `write_id`\"",
    ),
    (
        "R8 handle-of-its-own-gateway",
        "Bind's answer: \"A handle is valid in the gateway process that issued it and nowhere else\"; Client rules: \"The old handle is gone with the old process\"",
    ),
    (
        "A1 bind-first",
        "The row `denied`: \"Bind this gateway first if no Bind has bound it\"",
    ),
    (
        "A2 no-resend-behind-a-final-word",
        "The rows `denied` (\"Do not resend\"), `malformed_request` (\"the same line is refused again\"), `record_protected`, `unsupported_use` and the refusals of Bind that are not retryable",
    ),
    (
        "A3 resend-waits-for-the-answer",
        "The row `unavailable`: \"Resend a bounded number of times, each once the earlier line has its answer or on a new gateway\"",
    ),
    (
        "A4 one-reach",
        "The rows `reached` (\"Send no second `reach` on this binding\") and `ended` (\"Send no `reach` that names the source\")",
    ),
    (
        "A5 bind-behind-unsupported-version",
        "The row `unsupported_version`: \"Bind again with a version from the answer's `versions` that the host supports, or stop\"",
    ),
];

/// What the run saw of one rule.
#[derive(Default)]
pub struct Tally {
    pub instances: u64,
    pub broken: Vec<String>,
}

/// The tallies of every rule and the counts beside them, over the traces of one label.
#[derive(Default)]
pub struct Findings {
    pub rules: BTreeMap<&'static str, Tally>,
    pub counts: BTreeMap<String, u64>,
}

impl Findings {
    fn instance(&mut self, rule: &'static str) {
        self.rules.entry(rule).or_default().instances += 1;
    }

    fn broken(&mut self, rule: &'static str, place: String) {
        self.rules.entry(rule).or_default().broken.push(place);
    }

    fn count(&mut self, what: impl Into<String>) {
        *self.counts.entry(what.into()).or_default() += 1;
    }
}

/// One record of a trace file.
struct Record {
    number: usize,
    at: u128,
    side: u8,
    kind: u8,
    length: u64,
    payload: Vec<u8>,
}

fn records(text: &[u8]) -> Vec<Record> {
    let unhex = |hex: &[u8]| -> Vec<u8> {
        let digit = |byte: u8| (byte as char).to_digit(16).unwrap_or(0) as u8;
        hex.chunks(2)
            .map(|pair| digit(pair[0]) << 4 | pair.get(1).map_or(0, |low| digit(*low)))
            .collect()
    };
    (text.split(|byte| *byte == b'\n'))
        .filter(|line| !line.is_empty())
        .enumerate()
        .filter_map(|(number, line)| {
            let mut fields = line.splitn(5, |byte| *byte == b'\t');
            let at = std::str::from_utf8(fields.next()?).ok()?.parse().ok()?;
            let side = *fields.next()?.first()?;
            let kind = *fields.next()?.first()?;
            let length = std::str::from_utf8(fields.next()?).ok()?.parse().ok()?;
            let payload = fields.next()?;
            let payload = match payload.split_first() {
                Some((b'x', hex)) => unhex(hex),
                Some((_, text)) => text.to_vec(),
                None => Vec::new(),
            };
            Some(Record {
                number: number + 1,
                at,
                side,
                kind,
                length,
                payload,
            })
        })
        .collect()
}

/// A request as the client wrote it.
struct Asked {
    at: u128,
    operation: String,
    body: Map<String, Value>,
    /// The line without its request id: two lines with one key are one request sent twice.
    key: String,
    answered: bool,
    /// Whether the contract crate's decoding takes the line.
    decodes: bool,
    /// How many `changed` answers lead to this Read.
    follows: u32,
}

/// What Bind's request and its bound answer gave a gateway process.
#[derive(Default)]
struct Binding {
    versions: Vec<u64>,
    sources: Vec<String>,
    operations: Vec<String>,
    /// Set by the bound answer.
    version: Option<u64>,
    capabilities: Vec<(String, Vec<String>, bool)>,
    unsupported: Vec<String>,
    reached: bool,
    ended: HashSet<String>,
    whole_ended: bool,
}

fn text<'a>(object: &'a Map<String, Value>, member: &str) -> Option<&'a str> {
    object.get(member).and_then(Value::as_str)
}

fn words(object: &Map<String, Value>, member: &str) -> Vec<String> {
    (object.get(member).and_then(Value::as_array))
        .map(|list| {
            (list.iter())
                .filter_map(|word| word.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn numbers(object: &Map<String, Value>, member: &str) -> Vec<u64> {
    (object.get(member).and_then(Value::as_array))
        .map(|list| list.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default()
}

/// The operation and the body of a request line: the one member of its object, where that is an object.
fn request(line: &[u8]) -> Option<(String, Map<String, Value>)> {
    let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(line) else {
        return None;
    };
    if object.len() != 1 {
        return None;
    }
    let (operation, body) = object.into_iter().next()?;
    match body {
        Value::Object(body) => Some((operation, body)),
        _ => None,
    }
}

/// What the traces of one label share: the handles that earlier gateway processes issued, and the writes of `memory` by
/// the memory they were sent to, the principal and the `write_id`, which the contract holds across gateways.
#[derive(Default)]
pub struct Shared {
    handles: HashSet<String>,
    writes: HashMap<(String, String), (String, String)>,
    spent: HashSet<(String, String)>,
}

/// Holds one gateway process's records to the rules.
#[allow(clippy::too_many_lines)]
fn process(name: &str, records: &[Record], shared: &mut Shared, findings: &mut Findings) {
    let mut asked: Vec<Asked> = Vec::new();
    let mut pending: HashMap<String, Vec<usize>> = HashMap::new();
    let mut ids: HashSet<String> = HashSet::new();
    let mut binding = Binding::default();
    let mut issued: HashSet<String> = HashSet::new();
    // Values that a request id of a version 2 client is built from none of.
    let mut named: Vec<(&'static str, String)> = Vec::new();
    let mut must_stop: Option<usize> = None;
    let mut offered_behind_refusal: Option<Vec<u64>> = None;
    let mut follow: HashMap<(String, String, u64), u32> = HashMap::new();
    // The memory and the principal that a write of this gateway is sent under: Bind's workspace, its directory where
    // the statement maps it, and its principal.
    let mut identity = String::new();
    // The key of a request that met a final word, with the word and whether the gateway was bound and reached then.
    let mut finals: HashMap<String, (String, bool, bool)> = HashMap::new();
    let place = |number: usize| format!("{name}:{number}");
    findings.count("gateway processes");
    for record in records {
        match (record.side, record.kind) {
            (b'C', b'L' | b'P') => {
                findings.count("lines the client wrote");
                findings.instance("R1 line-decodes");
                let whole = record.length <= MOST_OF_A_LINE;
                let decodes = whole && decode_request(&record.payload).is_ok();
                if !decodes {
                    let why = if whole {
                        "the contract's decoding refuses it"
                    } else {
                        "over the line bound"
                    };
                    findings.broken(
                        "R1 line-decodes",
                        format!("{}: {why}", place(record.number)),
                    );
                }
                if let Some(at) = must_stop {
                    findings.broken(
                        "R5 version-offered",
                        format!("{}: a line behind the bound answer at record {at}, whose version was not offered", place(record.number)),
                    );
                }
                let Some((operation, body)) = request(&record.payload) else {
                    findings.count("lines the client wrote that are no request object");
                    continue;
                };
                findings.count(format!("requests: {operation}"));
                let bound = binding.version.is_some();
                let mut key_body = body.clone();
                key_body.remove("request_id");
                let key = format!("{operation} {}", Value::Object(key_body));
                // R2 and R3: the request id.
                if let Some(id) = text(&body, "request_id") {
                    findings.instance("R2 request-id-once");
                    if !ids.insert(id.to_owned()) {
                        findings.broken(
                            "R2 request-id-once",
                            format!(
                                "{}: the id of an earlier line of this gateway",
                                place(record.number)
                            ),
                        );
                    }
                    let mut here: Vec<(&'static str, String)> = Vec::new();
                    for (kind, member) in [
                        ("workspace id", "workspace"),
                        ("query", "query"),
                        ("write_id", "write_id"),
                    ] {
                        if let Some(value) = text(&body, member) {
                            here.push((kind, value.to_owned()));
                        }
                    }
                    if operation == "write" {
                        for form in ["correct", "retire", "refer"] {
                            let key = body
                                .get(form)
                                .and_then(Value::as_object)
                                .and_then(|form| text(form, "key"));
                            if let Some(key) = key {
                                here.push(("a write's key", key.to_owned()));
                            }
                        }
                    }
                    named.extend(here);
                    if binding.versions.contains(&2) || numbers(&body, "versions").contains(&2) {
                        findings.instance("R3 id-holds-no-named-value");
                        let held = (named.iter()).find(|(_, value)| {
                            id == value || (value.len() >= 8 && id.contains(value.as_str()))
                        });
                        if let Some((kind, _)) = held {
                            findings.broken(
                                "R3 id-holds-no-named-value",
                                format!("{}: the request id holds a {kind}", place(record.number)),
                            );
                        }
                    } else {
                        let held = (named.iter()).any(|(_, value)| {
                            id == value || (value.len() >= 8 && id.contains(value.as_str()))
                        });
                        if held {
                            findings.count("request ids of a version 1 client that hold a handle, a query or a workspace id");
                        }
                    }
                }
                // R8: a handle of another gateway process.
                if let Some(handle) = text(&body, "handle")
                    && shared.handles.contains(handle)
                    && !issued.contains(handle)
                {
                    findings.broken(
                        "R8 handle-of-its-own-gateway",
                        format!(
                            "{}: the handle of an earlier gateway process",
                            place(record.number)
                        ),
                    );
                }
                if operation == "bind" {
                    findings.instance("A5 bind-behind-unsupported-version");
                    let versions = numbers(&body, "versions");
                    if let Some(served) = offered_behind_refusal.take()
                        && !versions.iter().any(|version| served.contains(version))
                    {
                        findings.broken(
                            "A5 bind-behind-unsupported-version",
                            format!(
                                "{}: the Bind offers none of the versions that the refusal listed",
                                place(record.number)
                            ),
                        );
                    }
                    if !bound {
                        binding.versions = versions;
                        binding.sources = words(&body, "sources");
                        binding.operations = words(&body, "operations");
                        let mapped =
                            body.get("existing_project").and_then(Value::as_bool) == Some(true);
                        let directory = if mapped {
                            text(&body, "directory").unwrap_or_default()
                        } else {
                            ""
                        };
                        let workspace = if mapped {
                            ""
                        } else {
                            text(&body, "workspace").unwrap_or_default()
                        };
                        identity = format!(
                            "{workspace}\u{0}{directory}\u{0}{}",
                            text(&body, "principal").unwrap_or_default()
                        );
                    }
                } else {
                    findings.instance("A1 bind-first");
                    if !bound {
                        findings.broken(
                            "A1 bind-first",
                            format!(
                                "{}: a `{operation}` ahead of a bound answer",
                                place(record.number)
                            ),
                        );
                    }
                }
                // R4: an operation or a field that Bind and its answer gate.
                let lists = |list: &[String], word: &str| list.iter().any(|one| one == word);
                let serves = |source: &str, word: &str| {
                    (binding.capabilities.iter())
                        .any(|(name, operations, _)| name == source && lists(operations, word))
                };
                let version_2 = binding.version == Some(2);
                let gate = match operation.as_str() {
                    "reach" | "end" => Some(version_2 && lists(&binding.operations, &operation)),
                    "write" => {
                        let source = text(&body, "source").unwrap_or_default();
                        Some(
                            version_2
                                && lists(&binding.operations, "write")
                                && lists(&binding.sources, source)
                                && serves(source, "write"),
                        )
                    }
                    "capture" => Some(
                        version_2
                            && lists(&binding.operations, "capture")
                            && lists(&binding.sources, "memory")
                            && serves("memory", "capture")
                            && !lists(&binding.unsupported, "capture"),
                    ),
                    "find" if body.contains_key("candidates") => {
                        let takes = |source: &str| {
                            (binding.capabilities.iter())
                                .any(|(name, _, candidates)| name == source && *candidates)
                        };
                        let entries = body.get("candidates").and_then(Value::as_array);
                        let of_entries = entries.is_some_and(|entries| {
                            (entries.iter()).all(|entry| {
                                entry
                                    .get("source")
                                    .and_then(Value::as_str)
                                    .is_some_and(takes)
                            })
                        });
                        let of_sources = words(&body, "sources").iter().any(|source| takes(source));
                        Some(of_entries && of_sources)
                    }
                    _ => None,
                };
                if let Some(allowed) = gate {
                    findings.instance("R4 gated-operation");
                    if !allowed {
                        let what = if operation == "find" {
                            "`candidates` for a source whose capability takes none".to_owned()
                        } else {
                            format!("a `{operation}` that Bind and its answer do not allow")
                        };
                        findings.broken(
                            "R4 gated-operation",
                            format!("{}: {what}", place(record.number)),
                        );
                    }
                }
                // A4: one reach, and none of an ended source.
                if operation == "reach" {
                    findings.instance("A4 one-reach");
                    let entries = body
                        .get("sources")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let ended = (entries.iter()).any(|entry| {
                        entry
                            .get("source")
                            .and_then(Value::as_str)
                            .is_some_and(|source| binding.ended.contains(source))
                    });
                    if binding.reached || ended || binding.whole_ended {
                        let why = if binding.reached {
                            "behind a `reached`"
                        } else {
                            "names a source behind its `ended`"
                        };
                        findings.broken(
                            "A4 one-reach",
                            format!("{}: a `reach` {why}", place(record.number)),
                        );
                    }
                }
                // A3: a line written while an earlier one has no answer.
                let waiting: Vec<&Asked> = asked.iter().filter(|one| !one.answered).collect();
                if !waiting.is_empty() {
                    findings.count("lines written while an earlier line had no answer");
                    findings.instance("A3 resend-waits-for-the-answer");
                    if waiting.iter().any(|one| one.key == key) {
                        findings.broken(
                            "A3 resend-waits-for-the-answer",
                            format!(
                                "{}: the same request as a line that has no answer yet",
                                place(record.number)
                            ),
                        );
                    }
                }
                // A2: the same request behind a final word.
                if let Some((word, was_bound, was_reached)) = finals.get(&key) {
                    let excused = word == "denied"
                        && (*was_bound != bound || *was_reached != binding.reached);
                    if !excused {
                        findings.broken(
                            "A2 no-resend-behind-a-final-word",
                            format!(
                                "{}: the same request behind its `{word}`",
                                place(record.number)
                            ),
                        );
                    }
                }
                // R6: a Read that follows a `changed`.
                let mut follows = 0;
                if operation == "read" {
                    let pair = (
                        text(&body, "source").unwrap_or_default().to_owned(),
                        text(&body, "key").unwrap_or_default().to_owned(),
                        body.get("revision")
                            .and_then(Value::as_u64)
                            .unwrap_or(u64::MAX),
                    );
                    if let Some(depth) = follow.remove(&pair) {
                        follows = depth + 1;
                        findings.count("Reads that follow a `changed`");
                        if follows > 3 {
                            findings.broken(
                                "R6 changed-followed-at-most-thrice",
                                format!("{}: follow {follows} of one Read", place(record.number)),
                            );
                        }
                    }
                }
                // R7: a write of memory under a `write_id` that an earlier line to the same memory and principal held.
                if operation == "write" && text(&body, "source") == Some("memory") {
                    let form = (["put", "correct", "retire"].iter())
                        .find_map(|form| body.get(*form).map(|value| format!("{form} {value}")))
                        .unwrap_or_default();
                    if let Some(write_id) = text(&body, "write_id") {
                        let slot = (identity.clone(), write_id.to_owned());
                        if shared.spent.contains(&slot) {
                            findings.instance("R7 write-again-unchanged");
                            findings.broken(
                                "R7 write-again-unchanged",
                                format!(
                                    "{}: a write under a `write_id` behind its `write_id_reused`",
                                    place(record.number)
                                ),
                            );
                        } else if let Some((first, at)) = shared.writes.get(&slot) {
                            findings.instance("R7 write-again-unchanged");
                            if *first != form {
                                findings.broken("R7 write-again-unchanged", format!("{}: another form, pair or content than {at} under one `write_id`", place(record.number)));
                            }
                        } else {
                            shared.writes.insert(slot, (form, place(record.number)));
                        }
                    }
                }
                if let Some(id) = text(&body, "request_id") {
                    pending.entry(id.to_owned()).or_default().push(asked.len());
                }
                asked.push(Asked {
                    at: record.at,
                    operation,
                    body,
                    key,
                    answered: false,
                    decodes,
                    follows,
                });
            }
            (b'G', b'L' | b'P') => {
                findings.count("lines the gateway wrote");
                let Ok(Value::Object(answer)) = serde_json::from_slice::<Value>(&record.payload)
                else {
                    findings.count("lines the gateway wrote that are no JSON object");
                    continue;
                };
                let Some(id) = text(&answer, "request_id") else {
                    findings.count("answers with no request id");
                    continue;
                };
                let waiting = pending.get_mut(id).filter(|waiting| !waiting.is_empty());
                let Some(waiting) = waiting else {
                    findings.count("answers under an id that is not pending");
                    continue;
                };
                let index = waiting.remove(0);
                let one = &mut asked[index];
                one.answered = true;
                let deadline = one.body.get("deadline_ms").and_then(Value::as_u64);
                if let Some(deadline) = deadline
                    && record.at.saturating_sub(one.at) > u128::from(deadline + 250) * 1_000_000
                {
                    findings.count("answers later than the deadline and the grace");
                }
                let refusal = text(&answer, "refusal");
                let outcome = text(&answer, "outcome");
                let bound = binding.version.is_some();
                let word = refusal.or(outcome).unwrap_or("(an answer with no word)");
                findings.count(format!("answers: {} {word}", one.operation));
                // The checker's own control: the crate's decoding beside the gateway's word for the same line.
                match (one.decodes, refusal == Some("malformed_request")) {
                    (false, false) => findings
                        .count("lines that the decoding refuses and the gateway did not refuse"),
                    (true, true) => {
                        let with = if one.body.contains_key("candidates") {
                            " with `candidates`"
                        } else {
                            ""
                        };
                        findings.count(format!(
                            "lines that decode and the gateway refused as malformed: {}{with}",
                            one.operation
                        ));
                    }
                    _ => {}
                }
                match (one.operation.as_str(), refusal, outcome) {
                    ("bind", None, _) => {
                        findings.instance("R5 version-offered");
                        let version = answer.get("version").and_then(Value::as_u64);
                        if !bound {
                            binding.version = version.or(Some(0));
                            binding.capabilities = (answer
                                .get("capabilities")
                                .and_then(Value::as_array))
                            .map(|list| {
                                (list.iter().filter_map(Value::as_object))
                                    .map(|entry| {
                                        let source =
                                            text(entry, "source").unwrap_or_default().to_owned();
                                        let candidates = entry
                                            .get("candidates")
                                            .and_then(Value::as_bool)
                                            .unwrap_or(false);
                                        (source, words(entry, "operations"), candidates)
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                            binding.unsupported = (answer
                                .get("unsupported")
                                .and_then(Value::as_array))
                            .map(|list| {
                                (list.iter().filter_map(Value::as_object))
                                    .filter_map(|entry| text(entry, "operation").map(str::to_owned))
                                    .collect()
                            })
                            .unwrap_or_default();
                            if let Some(handle) = text(&answer, "handle") {
                                issued.insert(handle.to_owned());
                                named.push(("handle", handle.to_owned()));
                            }
                            if !version.is_some_and(|version| binding.versions.contains(&version)) {
                                must_stop = Some(record.number);
                            }
                        }
                    }
                    ("bind", Some("unsupported_version"), _) => {
                        offered_behind_refusal =
                            Some(numbers(&answer, "versions")).filter(|served| !served.is_empty());
                    }
                    ("bind", Some(word), _)
                        if word != "daemon_unreachable" && word != "daemon_busy" =>
                    {
                        findings.instance("A2 no-resend-behind-a-final-word");
                        finals.insert(one.key.clone(), (word.to_owned(), bound, binding.reached));
                    }
                    (_, Some("write_id_reused"), _) => {
                        findings.instance("A2 no-resend-behind-a-final-word");
                        if let Some(write_id) = text(&one.body, "write_id") {
                            shared.spent.insert((identity.clone(), write_id.to_owned()));
                        }
                        finals.insert(
                            one.key.clone(),
                            ("write_id_reused".to_owned(), bound, binding.reached),
                        );
                    }
                    (operation, Some(word), _)
                        if operation != "bind"
                            && word != "daemon_unreachable"
                            && word != "daemon_busy" =>
                    {
                        findings.instance("A2 no-resend-behind-a-final-word");
                        finals.insert(one.key.clone(), (word.to_owned(), bound, binding.reached));
                    }
                    (_, None, Some("denied")) => {
                        findings.instance("A2 no-resend-behind-a-final-word");
                        finals.insert(
                            one.key.clone(),
                            ("denied".to_owned(), bound, binding.reached),
                        );
                    }
                    ("read", None, Some("changed")) => {
                        findings.instance("R6 changed-followed-at-most-thrice");
                        let source = text(&one.body, "source").unwrap_or_default().to_owned();
                        let key = text(&answer, "key").unwrap_or_default().to_owned();
                        let revision = answer
                            .get("revision")
                            .and_then(Value::as_u64)
                            .unwrap_or(u64::MAX);
                        follow.insert((source, key, revision), one.follows);
                    }
                    ("reach", None, Some("reached")) => binding.reached = true,
                    ("end", None, Some("ended")) => match text(&one.body, "source") {
                        Some(source) => {
                            binding.ended.insert(source.to_owned());
                        }
                        None => binding.whole_ended = true,
                    },
                    _ => {}
                }
            }
            (b'X', _) => findings.count(format!(
                "gateway exits: {}",
                String::from_utf8_lossy(&record.payload)
            )),
            _ => {}
        }
    }
    let unanswered = asked.iter().filter(|one| !one.answered).count() as u64;
    *findings
        .counts
        .entry("requests with no answer at the end of the trace".to_owned())
        .or_default() += unanswered;

    shared.handles.extend(issued);
}

fn trace_files(paths: &[OsString]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for path in paths {
        let path = Path::new(path);
        if path.is_dir() {
            let mut inside: Vec<PathBuf> =
                (std::fs::read_dir(path).into_iter().flatten().flatten())
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension()
                            .is_some_and(|extension| extension == "trace")
                    })
                    .collect();
            inside.sort();
            files.extend(inside);
        } else {
            files.push(path.to_owned());
        }
    }
    files
}

/// Holds the traces of `files`, in their order, to the rules.
pub fn check(files: &[PathBuf]) -> Findings {
    let mut findings = Findings::default();
    for (rule, _) in RULES {
        findings.rules.entry(rule).or_default();
    }
    let mut shared = Shared::default();
    for (index, file) in files.iter().enumerate() {
        let Ok(text) = std::fs::read(file) else {
            findings.count("trace files that did not open");
            continue;
        };
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if index > 0 {
            findings.instance("R8 handle-of-its-own-gateway");
        }
        process(&name, &records(&text), &mut shared, &mut findings);
    }
    findings
}

pub fn main(args: &[OsString]) -> ExitCode {
    let mut label = "trace".to_owned();
    let mut paths: Vec<OsString> = Vec::new();
    let mut show = 3;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.to_str() {
            Some("--label") => {
                label = words
                    .next()
                    .map(|word| word.to_string_lossy().into_owned())
                    .unwrap_or_default()
            }
            Some("--show") => {
                show = words
                    .next()
                    .and_then(|word| word.to_str()?.parse().ok())
                    .unwrap_or(show)
            }
            _ => paths.push(word.clone()),
        }
    }
    if paths.is_empty() {
        eprintln!("usage: wiretap check [--label <text>] [--show <count>] <trace dir or file>...");
        return ExitCode::from(2);
    }
    let findings = check(&trace_files(&paths));
    let mut broken = 0;
    // The report goes out in one write, whose failure is the reader's: a reader that takes the first rows and leaves ends
    // nothing here.
    let mut report = String::new();
    for (rule, _) in RULES {
        let tally = &findings.rules[rule];
        broken += tally.broken.len();
        report += &format!(
            "{label}\t{rule}\tinstances {}\tbroken {}\n",
            tally.instances,
            tally.broken.len()
        );
        for place in tally.broken.iter().take(show) {
            report += &format!("{label}\t    {place}\n");
        }
    }
    for (what, count) in &findings.counts {
        report += &format!("{label}\t  count\t{what}\t{count}\n");
    }
    let _ = std::io::Write::write_all(&mut std::io::stdout().lock(), report.as_bytes());
    if broken == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
