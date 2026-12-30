//! The changes of one shared case file, one at a time and each inside the case format: an expected value, an expected
//! word, a bound moved by one, an input of a call or of a statement, the order of two steps, and a step of the store's
//! state left out. The loader decides which of them it takes.

use serde_json::{Map, Value, json};

use super::Original;

/// One changed file.
pub struct Mutant {
    pub id: String,
    /// `control`, `expectation`, `bound`, `input` or `order`.
    pub class: &'static str,
    /// The step that was changed, from 0, or `None` for a member of the case.
    pub step: Option<usize>,
    pub change: String,
    pub value: Value,
}

fn stem(original: &Original) -> String {
    let file = original.file.trim_end_matches(".json");
    format!("v{}-{file}", original.version)
}

impl Mutant {
    /// The file as it stands.
    pub fn control(original: &Original) -> Self {
        Self {
            id: format!("{}-control", stem(original)),
            class: "control",
            step: None,
            change: "the file as it stands".to_owned(),
            value: original.value.clone(),
        }
    }
}

/// A class, what changed, and the changed body of the step.
type Changes = Vec<(&'static str, String, Value)>;

/// The names a file's steps use, each list in the order of first use.
struct Names {
    gateways: Vec<String>,
    workspaces: Vec<String>,
    queries: Vec<String>,
    sources: Vec<String>,
}

impl Names {
    fn of(steps: &[Value]) -> Self {
        let mut names = Self {
            gateways: Vec::new(),
            workspaces: Vec::new(),
            queries: Vec::new(),
            sources: Vec::new(),
        };
        let add = |list: &mut Vec<String>, name: Option<&str>| {
            if let Some(name) = name
                && !list.iter().any(|held| held == name)
            {
                list.push(name.to_owned());
            }
        };
        for step in steps {
            add(&mut names.gateways, step["bind"]["gateway"].as_str());
            add(&mut names.workspaces, step["workspace"]["name"].as_str());
            add(&mut names.queries, step["find"]["query"].as_str());
            for source in step["bind"]["sources"].as_array().into_iter().flatten() {
                add(&mut names.sources, source.as_str());
            }
        }
        names
    }
}

/// The name behind `current` in `list`, where the list holds another.
fn next_of(list: &[String], current: &str) -> Option<String> {
    let at = list.iter().position(|held| held == current)?;
    let next = &list[(at + 1) % list.len()];
    (next != current).then(|| next.clone())
}

/// An object of one member.
fn one(name: &str, value: Value) -> Value {
    Value::Object(Map::from_iter([(name.to_owned(), value)]))
}

/// `body` with the member at `path` set to `value`, or left out.
fn with(body: &Value, path: &[&str], value: Option<Value>) -> Value {
    let mut changed = body.clone();
    let (last, parents) = path.split_last().expect("a path");
    let mut at = &mut changed;
    for name in parents {
        at = &mut at[*name];
    }
    let object = at.as_object_mut().expect("an object");
    match value {
        Some(value) => drop(object.insert((*last).to_owned(), value)),
        None => drop(object.remove(*last)),
    }
    changed
}

/// The other reports a source's report can be changed into, each with what changed.
fn other_reports(report: &Value) -> Vec<(String, Value)> {
    let source = &report["source"];
    let fresh = report.get("freshness").cloned().unwrap_or(json!("current"));
    let flipped = if fresh == "current" {
        "stale"
    } else {
        "current"
    };
    let complete =
        |fresh: &Value| json!({"source": source, "outcome": "complete", "freshness": fresh});
    let partial = |gap: &str, fresh: &Value| json!({"source": source, "outcome": "partial", "gap": gap, "freshness": fresh});
    let plain = |word: &str| json!({"source": source, "outcome": word});
    let now = json!("current");
    let found = match report["outcome"].as_str().unwrap_or_default() {
        "complete" => vec![
            (
                "complete -> partial scan_bound",
                partial("scan_bound", &fresh),
            ),
            ("complete -> unavailable", plain("unavailable")),
            ("complete -> denied", plain("denied")),
            ("freshness flipped", complete(&json!(flipped))),
        ],
        "partial" => vec![
            ("partial -> complete", complete(&fresh)),
            ("gap scan_bound -> deadline", partial("deadline", &fresh)),
            ("partial -> unavailable", plain("unavailable")),
            ("freshness flipped", partial("scan_bound", &json!(flipped))),
        ],
        "unavailable" => vec![
            ("unavailable -> denied", plain("denied")),
            ("unavailable -> complete current", complete(&now)),
        ],
        "denied" => vec![
            ("denied -> unavailable", plain("unavailable")),
            ("denied -> complete current", complete(&now)),
        ],
        _ => Vec::new(),
    };
    (found.into_iter())
        .map(|(change, report)| (change.to_owned(), report))
        .collect()
}

/// A deadline at each bound and one past each.
fn deadline(body: &Value, out: &mut Changes) {
    if let Some(was) = body.get("deadline_ms").and_then(Value::as_u64) {
        for other in [0, 1, 5000, 5001] {
            let change = format!("deadline_ms {was} -> {other}");
            out.push((
                "bound",
                change,
                with(body, &["deadline_ms"], Some(json!(other))),
            ));
        }
    }
}

/// The call on the next gateway of the file.
fn gateway(body: &Value, names: &Names, out: &mut Changes) {
    let was = body["gateway"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.gateways, was) {
        let change = format!("gateway {was} -> {other}");
        out.push((
            "input",
            change,
            with(body, &["gateway"], Some(json!(other))),
        ));
    }
}

fn find(body: &Value, names: &Names, timed: bool, out: &mut Changes) {
    let expect = &body["expect"];
    if let Some(count) = expect.get("count").and_then(Value::as_u64) {
        let others = [Some(count + 1), count.checked_sub(1)];
        for other in others.into_iter().flatten() {
            let change = format!("expect.count {count} -> {other}");
            let changed = with(body, &["expect", "count"], Some(json!(other)));
            out.push(("expectation", change, changed));
        }
    }
    let list =
        |name: &str| (expect.get(name).and_then(Value::as_array).cloned()).unwrap_or_default();
    let lists = [("includes", "excludes"), ("excludes", "includes")];
    for (from, to) in lists {
        for name in list(from) {
            let kept: Vec<Value> = list(from)
                .into_iter()
                .filter(|held| *held != name)
                .collect();
            let mut moved = list(to);
            moved.push(name.clone());
            let kept = (!kept.is_empty()).then(|| json!(kept));
            let changed = with(body, &["expect", from], kept);
            let changed = with(&changed, &["expect", to], Some(json!(moved)));
            let change = format!("expect: {name} moved from {from} to {to}");
            out.push(("expectation", change, changed));
        }
    }
    for (at, report) in list("sources").iter().enumerate() {
        for (change, other) in other_reports(report) {
            let mut reports = list("sources");
            reports[at] = other;
            let changed = with(body, &["expect", "sources"], Some(json!(reports)));
            out.push((
                "expectation",
                format!("expect.sources[{at}]: {change}"),
                changed,
            ));
        }
    }
    if let Some(limit) = body["limit"].as_u64() {
        for other in [Some(limit + 1), limit.checked_sub(1)]
            .into_iter()
            .flatten()
        {
            let change = format!("limit {limit} -> {other}");
            out.push(("bound", change, with(body, &["limit"], Some(json!(other)))));
        }
    }
    let query = body["query"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.queries, query) {
        let change = format!("query {query:?} -> {other:?}");
        out.push(("input", change, with(body, &["query"], Some(json!(other)))));
    }
    if let Some([Value::String(source)]) = body["sources"].as_array().map(Vec::as_slice)
        && let Some(other) = next_of(&names.sources, source)
    {
        let change = format!("sources [{source}] -> [{other}]");
        out.push((
            "input",
            change,
            with(body, &["sources"], Some(json!([other]))),
        ));
    }
    if let Some(candidates) = body.get("candidates").and_then(Value::as_array)
        && let Some(first) = candidates.first()
    {
        let revision = first["revision"].as_u64().unwrap_or_default();
        let mut ahead = candidates.clone();
        ahead[0]["revision"] = json!(revision + 1);
        let change = format!("candidates[0].revision {revision} -> {}", revision + 1);
        out.push((
            "bound",
            change,
            with(body, &["candidates"], Some(json!(ahead))),
        ));
        let mut renamed = candidates.clone();
        renamed[0]["key"] = json!("conformance-another");
        let change = "candidates[0].key -> conformance-another".to_owned();
        out.push((
            "input",
            change,
            with(body, &["candidates"], Some(json!(renamed))),
        ));
    }
    gateway(body, names, out);
    if timed {
        deadline(body, out);
    }
}

fn read(body: &Value, names: &Names, timed: bool, out: &mut Changes) {
    let expect = &body["expect"];
    let key = (body["key"].as_object()).and_then(|key| key.iter().next());
    if let Some(was) = expect.get("outcome").and_then(Value::as_str) {
        for word in ["content", "changed", "missing", "denied", "unavailable"] {
            let mut other = expect.clone();
            let object = other.as_object_mut().expect("an expectation");
            object.insert("outcome".to_owned(), json!(word));
            if matches!(word, "content" | "changed") {
                let named = key.and_then(|(_, memory)| memory.as_str());
                match (object.contains_key("memory"), named) {
                    (true, _) => {}
                    (false, Some(memory)) => {
                        drop(object.insert("memory".to_owned(), json!(memory)))
                    }
                    (false, None) => continue,
                }
            } else {
                object.remove("memory");
                object.remove("label");
            }
            if word == was {
                continue;
            }
            let change = format!("expect.outcome {was} -> {word}");
            let joined = object.remove("equal_to").is_some();
            if joined {
                let apart = with(body, &["expect"], Some(other.clone()));
                out.push(("expectation", format!("{change}, equal_to left out"), apart));
                other["equal_to"] = expect["equal_to"].clone();
            }
            out.push(("expectation", change, with(body, &["expect"], Some(other))));
        }
    }
    if let Some((form, memory)) = key {
        let other = match form.as_str() {
            "first" => Some("latest"),
            "latest" => Some("first"),
            _ => None,
        };
        if let Some(other) = other {
            let changed = with(body, &["key"], Some(one(other, memory.clone())));
            out.push(("input", format!("key {form} -> {other}"), changed));
        }
        let ahead = with(body, &["key"], Some(one("ahead", memory.clone())));
        out.push(("bound", format!("key {form} -> ahead"), ahead));
        let unwritten = with(body, &["key"], Some(json!("unwritten")));
        out.push(("input", format!("key {form} -> unwritten"), unwritten));
    }
    let source = body["source"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.sources, source) {
        let change = format!("source {source} -> {other}");
        out.push(("input", change, with(body, &["source"], Some(json!(other)))));
    }
    gateway(body, names, out);
    if timed {
        deadline(body, out);
    }
}

fn bind(body: &Value, names: &Names, out: &mut Changes) {
    let expect = &body["expect"];
    let offered: Vec<u64> = (body["versions"].as_array().into_iter().flatten())
        .filter_map(Value::as_u64)
        .collect();
    if let Some(bound) = expect.get("bound") {
        for word in ["daemon_unreachable", "already_bound"] {
            let change = format!("expect bound -> refused {word}");
            let changed = with(body, &["expect"], Some(json!({"refused": word})));
            out.push(("expectation", change, changed));
        }
        let stated = bound.get("version").and_then(Value::as_u64);
        let was = stated.or(offered.first().copied()).unwrap_or(1);
        let other = if was == 1 { 2 } else { 1 };
        let change = format!("expect.bound.version {stated:?} -> {other}");
        let changed = with(body, &["expect", "bound", "version"], Some(json!(other)));
        out.push(("expectation", change, changed));
        for (source, class) in bound["retention"].as_object().into_iter().flatten() {
            let other = if class == "durable" {
                "transient"
            } else {
                "durable"
            };
            let path = ["expect", "bound", "retention", source.as_str()];
            let change = format!("expect.bound.retention.{source} {class} -> {other}");
            out.push(("expectation", change, with(body, &path, Some(json!(other)))));
        }
    } else if let Some(word) = expect.get("refused").and_then(Value::as_str) {
        let changed = with(body, &["expect"], Some(json!({"bound": {}})));
        out.push((
            "expectation",
            format!("expect refused {word} -> bound"),
            changed,
        ));
        let words = [
            "daemon_busy",
            "already_bound",
            "unsupported_version",
            "malformed_request",
            "directory_unresolved",
        ];
        for other in words.into_iter().filter(|other| *other != word) {
            let change = format!("expect refused {word} -> refused {other}");
            let changed = with(body, &["expect"], Some(json!({"refused": other})));
            out.push(("expectation", change, changed));
        }
    }
    let principal = body["principal"].as_str().unwrap_or_default();
    let other = if principal == "alice" { "bob" } else { "alice" };
    let change = format!("principal {principal} -> {other}");
    out.push((
        "input",
        change,
        with(body, &["principal"], Some(json!(other))),
    ));
    let workspace = body["workspace"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.workspaces, workspace) {
        let change = format!("workspace {workspace} -> {other}");
        out.push((
            "input",
            change,
            with(body, &["workspace"], Some(json!(other))),
        ));
    }
    let session = body["host_session"].as_str().unwrap_or_default();
    let other = format!("{session}-another");
    let change = format!("host_session {session} -> {other}");
    out.push((
        "input",
        change,
        with(body, &["host_session"], Some(json!(other))),
    ));
    if let [version @ (1 | 2)] = offered[..] {
        let other = 3 - version;
        let change = format!("versions [{version}] -> [{other}]");
        out.push((
            "input",
            change,
            with(body, &["versions"], Some(json!([other]))),
        ));
    }
    for member in ["sources", "operations"] {
        let held = body[member].as_array().cloned().unwrap_or_default();
        for (at, word) in held.iter().enumerate().filter(|_| held.len() > 1) {
            let mut fewer = held.clone();
            fewer.remove(at);
            let change = format!("{member} without {word}");
            out.push(("input", change, with(body, &[member], Some(json!(fewer)))));
        }
    }
}

fn text(kind: &str, body: &Value, names: &Names, out: &mut Changes) {
    let summary = body["summary"].as_str().unwrap_or_default();
    if let Some((rest, last)) = summary.rsplit_once(' ') {
        let change = format!("summary loses its last word {last:?}");
        out.push(("input", change, with(body, &["summary"], Some(json!(rest)))));
    }
    if kind != "put" {
        return;
    }
    let writer = body["writer"].as_str().unwrap_or_default();
    let other = if writer == "user" {
        "assistant"
    } else {
        "user"
    };
    let change = format!("writer {writer} -> {other}");
    out.push(("input", change, with(body, &["writer"], Some(json!(other)))));
    let workspace = body["workspace"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.workspaces, workspace) {
        let change = format!("workspace {workspace} -> {other}");
        out.push((
            "input",
            change,
            with(body, &["workspace"], Some(json!(other))),
        ));
    }
    if let Some(author) = body.get("author").and_then(Value::as_str) {
        let other = if author == "alice" { "bob" } else { "alice" };
        let change = format!("author {author} -> {other}");
        out.push(("input", change, with(body, &["author"], Some(json!(other)))));
        let (change, own) = match body.get("own") {
            Some(_) => ("own left out", None),
            None => ("own: true", Some(json!(true))),
        };
        out.push(("input", change.to_owned(), with(body, &["own"], own)));
    }
}

fn store(body: &Value, out: &mut Changes) {
    let (was, other) = match body.as_str() {
        Some("restarted") => ("restarted", "unavailable"),
        Some(was) => (was, "restarted"),
        None => ("behind", "restarted"),
    };
    out.push(("input", format!("{was} -> {other}"), json!(other)));
}

fn write(body: &Value, out: &mut Changes) {
    if let Some(memory) = body["expect"]["written"].get("memory") {
        let others = [
            ("changed", json!({"changed": {"memory": memory}})),
            ("missing", json!({"missing": {}})),
            ("denied", json!("denied")),
            ("unavailable", json!("unavailable")),
            (
                "refused write_id_reused",
                json!({"refused": "write_id_reused"}),
            ),
        ];
        for (word, other) in others {
            let change = format!("expect written -> {word}");
            out.push(("expectation", change, with(body, &["expect"], Some(other))));
        }
    }
    if let Some(id) = body.get("write_id").and_then(Value::as_str) {
        let other = json!(format!("{id}-another"));
        let change = "write_id -> another".to_owned();
        out.push(("input", change, with(body, &["write_id"], Some(other))));
    }
    if let Some(memory) = body.pointer("/form/correct/key/first") {
        let other = one("latest", memory.clone());
        let change = "form.correct.key first -> latest".to_owned();
        out.push((
            "input",
            change,
            with(body, &["form", "correct", "key"], Some(other)),
        ));
    }
}

fn reach(body: &Value, names: &Names, out: &mut Changes) {
    let was = body["expect"].as_str().unwrap_or_default();
    let other = if was == "reached" {
        "denied"
    } else {
        "reached"
    };
    let change = format!("expect {was} -> {other}");
    out.push((
        "expectation",
        change,
        with(body, &["expect"], Some(json!(other))),
    ));
    let workspace = body["sources"][0]["workspace"].as_str().unwrap_or_default();
    if let Some(other) = next_of(&names.workspaces, workspace) {
        let mut sources = body["sources"].clone();
        sources[0]["workspace"] = json!(other);
        let change = format!("sources[0].workspace {workspace} -> {other}");
        out.push(("input", change, with(body, &["sources"], Some(sources))));
    }
}

fn end(body: &Value, out: &mut Changes) {
    let was = body["expect"].as_str().unwrap_or_default();
    let other = if was == "ended" { "denied" } else { "ended" };
    let change = format!("expect {was} -> {other}");
    out.push((
        "expectation",
        change,
        with(body, &["expect"], Some(json!(other))),
    ));
    if body.get("source").is_some() {
        let change = "source left out, which ends the binding".to_owned();
        out.push(("input", change, with(body, &["source"], None)));
    }
}
pub fn of(original: &Original) -> Vec<Mutant> {
    // Every change of the file, each with an id that names the file and counts the change. The first Find and the first
    // Read of a file alone take the deadline's bounds.
    let case = &original.value;
    let steps = case["steps"].as_array().expect("a case's steps");
    let names = Names::of(steps);
    let mut found: Vec<(&'static str, Option<usize>, String, Value)> = Vec::new();
    let (mut finds, mut reads) = (0, 0);
    for (at, step) in steps.iter().enumerate() {
        let member = step.as_object().and_then(|step| step.iter().next());
        let (kind, body) = member.expect("a step of one member");
        let mut changed = Changes::new();
        match kind.as_str() {
            "find" => {
                finds += 1;
                find(body, &names, finds == 1, &mut changed);
            }
            "read" => {
                reads += 1;
                read(body, &names, reads == 1, &mut changed);
            }
            "bind" => bind(body, &names, &mut changed),
            "put" | "correct" => text(kind, body, &names, &mut changed),
            "store" => store(body, &mut changed),
            "write" => write(body, &mut changed),
            "reach" => reach(body, &names, &mut changed),
            "end" => end(body, &mut changed),
            _ => {}
        }
        for (class, change, body) in changed {
            let mut value = case.clone();
            value["steps"][at] = one(kind, body);
            found.push((class, Some(at), format!("{kind}: {change}"), value));
        }
        if let Some(next) = steps.get(at + 1)
            && next != step
        {
            let mut value = case.clone();
            let swapped = value["steps"].as_array_mut().expect("the steps");
            swapped.swap(at, at + 1);
            let behind = next.as_object().and_then(|next| next.keys().next());
            let behind = behind.expect("a step of one member");
            let change = format!("{kind} swapped with the {behind} behind it");
            found.push(("order", Some(at), change, value));
        }
        let states = [
            "correct", "retire", "hide", "store", "close", "reach", "end",
        ];
        if states.contains(&kind.as_str()) {
            let mut value = case.clone();
            let fewer = value["steps"].as_array_mut().expect("the steps");
            fewer.remove(at);
            found.push(("order", Some(at), format!("{kind} left out"), value));
        }
    }
    let bound = case.get("scan_bound").and_then(Value::as_u64);
    let others = match bound {
        Some(rows) => vec![Some(rows + 1), rows.checked_sub(1)],
        None => vec![Some(1)],
    };
    for other in others.into_iter().flatten() {
        let change = format!("scan_bound {bound:?} -> {other}");
        found.push((
            "bound",
            None,
            change,
            with(case, &["scan_bound"], Some(json!(other))),
        ));
    }
    if case.get("capability").is_some() {
        let change = "capability left out".to_owned();
        found.push(("input", None, change, with(case, &["capability"], None)));
    }
    let stem = stem(original);
    (found.into_iter().enumerate())
        .map(|(number, (class, step, change, value))| Mutant {
            id: format!("{stem}-{number:03}"),
            class,
            step,
            change,
            value,
        })
        .collect()
}
