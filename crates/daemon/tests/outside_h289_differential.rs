//! Outside seat h289 (explore, fields), a prototype on a branch of its own and no part of any ticket: differential
//! testing of the conformance suite's two providers, as compiler writers hold two compilers against each other.
//!
//! A seeded generator writes case files inside the loader's grammar (`portable-conformance/src/case.rs`): workspaces
//! (plain or mapped), puts with authors and own memories, corrections, retirements, the store's restart, Binds of
//! versions 1 and 2, `reach`, `end`, Finds (with candidates of `host_records`), Reads and closes, on up to four
//! gateways, three workspaces and three principals. Every Find and Read carries the empty expectation. Each case is
//! loaded by `load_cases`, run by the suite's own `run` on the scripted provider and on a real build of this checkout,
//! each behind a recorder, and the two answer streams are compared step by step once keys, revisions, handles and the
//! provider's root are replaced by the case's own names. A difference is named by a signature, and `shrink` removes
//! steps while the signature stands.
//!
//! The lane is driven by the environment: `H289_OUT` (a directory for the records), `H289_MODE` (`run`, `replay`,
//! `dir`, `shrink`, `joint` or `hand`), `H289_SEEDS` (`a..b`) for `run`, `H289_CASE` (a case file, or a directory of
//! them for `dir`) for `replay`, `dir` and `shrink`, `H289_SIG` (a signature) and `H289_NAME` for `shrink`, and
//! `H289_PAIR` for the two providers held against each other (`scripted-real` where it is not set; `real-real` and
//! `scripted-scripted` for the control; `pinned-real` and `scripted-pinned` for the pinned build of release 1). With
//! no `H289_OUT` the test does nothing and passes. `outside_h289/README.md` lists the commands and the seeds' profiles.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;

use std::collections::HashMap;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Instant;

use gateway_process::{private_dir, seeding_launcher};
use portable_conformance::{
    BuildProvider, Launch, Opened, Provider, ProviderError, ScriptedProvider, Sent, SentCapture,
    Statement, StoreState, Stored, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use serde_json::{Map, Value, json};

/// The revision of the host that the lane passes to the suite.
const HOST_REVISION: &str = "outside-h289-differential";

/// What stands in a generated workspace name for the part that each run replaces, since one real-build provider
/// refuses a workspace id stated twice over its life.
const UNIQUE: &str = "UNIQ";

/// A data root, a development payload and the launch of this crate's binary over it, with the test seeder in the
/// place of its seeding mode, as `portable_build.rs` builds it, and with a configuration directory of its own.
struct Build {
    scratch: tempfile::TempDir,
    launcher: PathBuf,
}

impl Build {
    /// The pinned build of release 1, as the README's block starts it, under a data root of this lane's own.
    fn pinned() -> (Self, BuildProvider) {
        let scratch = private_dir();
        let data = scratch.path().join("data");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(&data)
            .expect("the data root");
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let repository = std::fs::canonicalize(repository).expect("the checkout");
        let provider = BuildProvider::from_release(&repository, &data).expect("the pinned build");
        let launcher = PathBuf::new();
        (Self { scratch, launcher }, provider)
    }

    fn new() -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        let mut tool = (std::fs::OpenOptions::new().write(true).create_new(true))
            .mode(0o700)
            .open(payload.join("bin/tool"))
            .expect("a new program");
        tool.write_all(b"#dev-binary-bytes")
            .expect("the program's text");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        for directory in ["data", "config"] {
            (std::fs::DirBuilder::new().mode(0o700))
                .create(scratch.path().join(directory))
                .expect("a private directory");
        }
        let launcher = seeding_launcher(scratch.path());
        Self { scratch, launcher }
    }

    fn provider(&self) -> BuildProvider {
        let payload = self.scratch.path().join("payload");
        let config = self.scratch.path().join("config");
        let launch = Launch {
            launcher: self.launcher.clone(),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ("XDG_CONFIG_HOME".into(), config.into_os_string()),
            ],
        };
        BuildProvider::new(launch, &self.scratch.path().join("data")).expect("the provider")
    }
}

struct Recorder<'p> {
    inner: &'p mut dyn Provider,
    /// One event for each call the suite made: its operation, its request and its answer or the provider's error.
    events: Vec<Value>,
}

fn answered<T: serde::Serialize>(result: &Result<T, ProviderError>) -> Value {
    match result {
        Ok(answer) => serde_json::to_value(answer).expect("an answer encodes"),
        Err(ProviderError(said)) => json!({"provider_error": said}),
    }
}

fn line_value(line: &[u8]) -> Value {
    serde_json::from_slice(line).unwrap_or(Value::Null)
}

fn statement_value(statement: &Statement) -> Value {
    match statement {
        Statement::Workspace {
            workspace,
            directory,
            existing_project,
            resolves,
        } => json!({"workspace": {"id": workspace, "directory": directory,
            "existing_project": existing_project, "resolves": resolves}}),
        Statement::Put { workspace, memory } => json!({"put": {"workspace": workspace,
            "category": memory.content.category, "summary": memory.content.summary,
            "rationale": memory.content.rationale, "writer": memory.writer, "lineage": memory.lineage,
            "author": memory.author, "own": memory.own}}),
        Statement::Correct {
            key,
            revision,
            summary,
            rationale,
        } => {
            json!({"correct": {"key": key, "revision": revision, "summary": summary, "rationale": rationale}})
        }
        Statement::Retire { key, revision } => {
            json!({"retire": {"key": key, "revision": revision}})
        }
        Statement::Caution {
            key,
            revision,
            caution,
        } => {
            json!({"caution": {"key": key, "revision": revision, "label": format!("{caution:?}")}})
        }
        Statement::Hide { key, revision } => json!({"hide": {"key": key, "revision": revision}}),
    }
}

impl Recorder<'_> {
    fn call(&mut self, op: &str, gateway: &str, line: &[u8], answer: Value) {
        self.events.push(
            json!({"op": op, "gateway": gateway, "request": line_value(line), "answer": answer}),
        );
    }
}

impl Provider for Recorder<'_> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let result = self.inner.open(scan_bound);
        let answer = match &result {
            Ok(opened) => json!({"root": opened.root}),
            Err(ProviderError(said)) => json!({"provider_error": said}),
        };
        self.events
            .push(json!({"op": "open", "request": {"scan_bound": scan_bound}, "answer": answer}));
        result
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let result = self.inner.seed(statement);
        let answer = match &result {
            Ok(Some(stored)) => json!({"key": stored.key, "revision": stored.revision}),
            Ok(None) => json!("stored"),
            Err(ProviderError(said)) => json!({"provider_error": said}),
        };
        self.events
            .push(json!({"op": "seed", "request": statement_value(statement), "answer": answer}));
        result
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        let result = self.inner.set_store(state);
        let answer = match &result {
            Ok(()) => json!("set"),
            Err(ProviderError(said)) => json!({"provider_error": said}),
        };
        let request = serde_json::to_value(state).expect("a store state encodes");
        self.events
            .push(json!({"op": "store", "request": request, "answer": answer}));
        result
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let result = self.inner.bind(gateway, request);
        self.call("bind", gateway, &request.line(), answered(&result));
        result
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let result = self.inner.reach(gateway, request);
        self.call("reach", gateway, &request.line(), answered(&result));
        result
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let result = self.inner.end(gateway, request);
        self.call("end", gateway, &request.line(), answered(&result));
        result
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let result = self.inner.write(gateway, request);
        self.call("write", gateway, &request.line(), answered(&result));
        result
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let result = self.inner.capture(gateway, request);
        self.call("capture", gateway, &request.line(), answered(&result));
        result
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let result = self.inner.find(gateway, request);
        self.call("find", gateway, &request.line(), answered(&result));
        result
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let result = self.inner.read(gateway, request);
        self.call("read", gateway, &request.line(), answered(&result));
        result
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let result = self.inner.close(gateway);
        let answer = match &result {
            Ok(()) => json!("closed"),
            Err(ProviderError(said)) => json!({"provider_error": said}),
        };
        self.events.push(
            json!({"op": "close", "gateway": gateway, "request": Value::Null, "answer": answer}),
        );
        result
    }

    fn bind_wait(&self) -> std::time::Duration {
        self.inner.bind_wait()
    }
}

#[derive(Default)]
struct Names {
    /// The keys that the puts returned, in their order, the revisions each returned, the handles that the Binds
    /// issued and the provider's root: what the contract leaves to a provider, replaced by the case's own names.
    keys: Vec<String>,
    revisions: HashMap<String, Vec<u64>>,
    handles: Vec<String>,
    root: Option<String>,
}

impl Names {
    fn of(events: &[Value]) -> Self {
        let mut names = Self::default();
        for event in events {
            let answer = &event["answer"];
            match event["op"].as_str() {
                Some("open") => names.root = answer["root"].as_str().map(str::to_owned),
                Some("seed") => {
                    if let (Some(key), Some(revision)) =
                        (answer["key"].as_str(), answer["revision"].as_u64())
                    {
                        if !names.keys.iter().any(|known| known == key) {
                            names.keys.push(key.to_owned());
                        }
                        let held = names.revisions.entry(key.to_owned()).or_default();
                        if !held.contains(&revision) {
                            held.push(revision);
                        }
                    }
                }
                Some("bind") => {
                    if let Some(handle) = answer["handle"].as_str() {
                        names.handles.push(handle.to_owned());
                    }
                }
                _ => {}
            }
        }
        names
    }

    fn revision(&self, key: &str, revision: u64) -> Value {
        let held = self.revisions.get(key);
        match held.and_then(|held| held.iter().position(|known| *known == revision)) {
            Some(at) => json!(format!("r{at}")),
            None => json!("r?"),
        }
    }

    /// `value` with each key, revision, handle and root of the provider replaced. `key` is the key that a revision
    /// beside no key of its own belongs to, as a Read's content does.
    fn named(&self, value: &Value, key: Option<&str>) -> Value {
        match value {
            Value::String(text) => {
                if let Some(at) = self.keys.iter().position(|known| known == text) {
                    json!(format!("K{at}"))
                } else if let Some(at) = self.handles.iter().position(|known| known == text) {
                    json!(format!("H{at}"))
                } else if let Some(rest) = (self.root.as_deref())
                    .and_then(|root| text.strip_prefix(root))
                    .filter(|_| self.root.as_deref().is_some_and(|root| root.len() > 1))
                {
                    json!(format!("<root>{rest}"))
                } else {
                    value.clone()
                }
            }
            Value::Array(items) => items.iter().map(|item| self.named(item, key)).collect(),
            Value::Object(members) => {
                let own = (members.get("key").and_then(Value::as_str))
                    .filter(|own| self.revisions.contains_key(*own))
                    .or(key);
                let mut named = Map::new();
                for (name, member) in members {
                    let member = match (name.as_str(), member.as_u64(), own) {
                        ("revision", Some(revision), Some(own)) => self.revision(own, revision),
                        _ => self.named(member, own),
                    };
                    named.insert(name.clone(), member);
                }
                Value::Object(named)
            }
            _ => value.clone(),
        }
    }
}

fn normalised(events: &[Value], memory_alone: bool) -> Vec<Value> {
    let names = Names::of(events);
    (events.iter())
        .map(|event| {
            let read_key = event["request"]["read"]["key"].as_str();
            let mut answer = names.named(&event["answer"], read_key);
            // A build lists its own sources: the scripted provider lists two more under version 1, which no case here names,
            // and the pinned build of release 1 lists `memory` alone.
            if let Some(listed) = answer.get_mut("capabilities").and_then(Value::as_array_mut) {
                listed.retain(|of| {
                    of["source"] == "memory" || (of["source"] == "host_records" && !memory_alone)
                });
            }
            json!({"op": event["op"], "gateway": event["gateway"],
                "request": names.named(&event["request"], None), "answer": answer})
        })
        .collect()
}

/// The first place at which two values differ: its path and the two values there.
fn difference(left: &Value, right: &Value, path: &str) -> Option<(String, Value, Value)> {
    match (left, right) {
        (Value::Object(one), Value::Object(other)) => {
            let mut names: Vec<&String> = one.keys().chain(other.keys()).collect();
            names.sort();
            names.dedup();
            names.into_iter().find_map(|name| {
                let at = format!("{path}/{name}");
                match (one.get(name), other.get(name)) {
                    (Some(one), Some(other)) => difference(one, other, &at),
                    (one, other) => {
                        let absent = || json!("(absent)");
                        Some((
                            at,
                            one.cloned().unwrap_or_else(absent),
                            other.cloned().unwrap_or_else(absent),
                        ))
                    }
                }
            })
        }
        (Value::Array(one), Value::Array(other)) => {
            if one.len() != other.len() {
                return Some((format!("{path}/len"), json!(one.len()), json!(other.len())));
            }
            (one.iter().zip(other).enumerate())
                .find_map(|(at, (one, other))| difference(one, other, &format!("{path}/{at}")))
        }
        _ => (left != right).then(|| (path.to_owned(), left.clone(), right.clone())),
    }
}

/// The word that classes an answer: a provider's error, a refusal, an outcome word, or what kind of answer it is.
fn word(answer: &Value) -> String {
    if answer.get("provider_error").is_some() {
        "provider_error".to_owned()
    } else if let Some(refusal) = answer.get("refusal").and_then(Value::as_str) {
        format!("refusal {refusal}")
    } else if let Some(outcome) = answer.get("outcome").and_then(Value::as_str) {
        format!("outcome {outcome}")
    } else if answer.get("results").is_some() {
        "found".to_owned()
    } else if answer.get("handle").is_some() {
        "bound".to_owned()
    } else if let Some(said) = answer.as_str() {
        said.to_owned()
    } else {
        "other".to_owned()
    }
}

fn pair_of(result: &Value) -> String {
    format!(
        "{}:{}:{}",
        result["source"], result["key"], result["revision"]
    )
}

/// Where two answers to one call part: a short path, and the two values there. A Find's reports are compared ahead of
/// its results, and its results as a set ahead of their order.
fn parted(op: &str, scripted: &Value, real: &Value) -> Option<(String, Value, Value)> {
    if scripted == real {
        return None;
    }
    let (one, other) = (word(scripted), word(real));
    if one != other {
        return Some((
            format!(" answers {one} != {other}"),
            scripted.clone(),
            real.clone(),
        ));
    }
    if op == "find" {
        if let Some(found) = difference(&scripted["sources"], &real["sources"], "/sources") {
            return Some(found);
        }
        if let (Some(one), Some(other)) =
            (scripted["results"].as_array(), real["results"].as_array())
        {
            let sorted = |results: &Vec<Value>| {
                let mut sorted = results.clone();
                sorted.sort_by_key(pair_of);
                sorted
            };
            let (one, other) = (sorted(one), sorted(other));
            let pairs = |results: &Vec<Value>| results.iter().map(pair_of).collect::<Vec<_>>();
            if pairs(&one) != pairs(&other) {
                return Some((
                    "/results/set".to_owned(),
                    json!(pairs(&one)),
                    json!(pairs(&other)),
                ));
            }
            if let Some(found) = difference(&json!(one), &json!(other), "/results") {
                return Some(found);
            }
            return Some((
                "/results/order".to_owned(),
                scripted["results"].clone(),
                real["results"].clone(),
            ));
        }
    }
    difference(scripted, real, "")
}

/// A name for a difference that holds for every case with the same cause: the call, the place with its positions
/// left out, and the two words where they are short.
fn signature(op: &str, path: &str, scripted: &Value, real: &Value) -> String {
    let place: Vec<&str> = (path.split('/'))
        .map(|part| {
            let position = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            if position { "*" } else { part }
        })
        .collect();
    let place = place.join("/");
    let short = |value: &Value| match value {
        Value::String(text) if text.len() <= 40 => text.clone(),
        Value::String(_) => "(text)".to_owned(),
        Value::Array(_) => "(list)".to_owned(),
        Value::Object(_) => "(object)".to_owned(),
        other => other.to_string(),
    };
    if path.starts_with(' ') {
        format!("{op}:{path}")
    } else if place.ends_with("/len") {
        let longer = if scripted.as_u64() > real.as_u64() {
            "scripted"
        } else {
            "real"
        };
        format!("{op}:{place}: the {longer} answer holds more")
    } else if place.ends_with("/set") || place.ends_with("/order") {
        format!("{op}:{place}")
    } else {
        format!("{op}:{place}: {} != {}", short(scripted), short(real))
    }
}

struct Rng(u64);

impl Rng {
    /// SplitMix64, as the tree's own lane of generated sequences draws.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

/// Words of which none holds another and none is a stop word of the gateway, so that a term is a whole word of a text
/// under either provider's matching.
const WORDS: [&str; 24] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliett",
    "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo", "sierra", "tango",
    "uniform", "victor", "whiskey", "yankee",
];

/// The case's name of the memory that no binding reaches.
const SENTINEL: &str = "zz";

struct Binding {
    workspace: usize,
    version: u32,
    sources: Vec<String>,
    operations: Vec<String>,
    reached: bool,
    /// The aliases that an `end` ended.
    ended: Vec<String>,
}

#[derive(Default)]
struct Gateway {
    /// A call named the gateway since its last close.
    started: bool,
    binding: Option<Binding>,
    /// An `end` ended the gateway's binding, so it takes no other until it is closed.
    ended: bool,
}

struct Memory {
    name: String,
    live: bool,
    /// The build's seeding refuses a correction or a retirement of a memory with an author that the whole workspace
    /// reads, unless its lineage is `eidnara_memory`: the build's rule and none of the contract's, so none is drawn.
    frozen: bool,
}

struct Generator {
    rng: Rng,
    words: Vec<&'static str>,
    outside: &'static str,
    principals: usize,
    /// The memory each workspace reaches: its own, or that of the project at its directory.
    projects: Vec<String>,
    memories: Vec<Memory>,
    gateways: Vec<Gateway>,
    steps: Vec<Value>,
    /// The kind of text that a seed of the texts profile draws beside plain words; `None` in the plain profile.
    kind: Option<u64>,
    /// The case declares a workspace whose directory does not resolve.
    unresolved: bool,
    /// The seed is of the profile that draws refused calls.
    refusals: bool,
    /// The seed is of the profile whose workspaces and principals carry names that look equal.
    names: bool,
    /// Where the names profile begins in its list of principals.
    name_shift: usize,
    /// The seed is of the profile that puts many memories of few words into one workspace.
    crowded: bool,
    /// The seed is of the profile that keeps to what the pinned build of release 1 serves.
    release_1: bool,
    /// The seed is of the profile that sends each Find at two limits.
    prefixes: bool,
    /// The seed is of the profile of version 2 alone, with aliases mapped and authors named in most places.
    dense: bool,
    /// The scan bound of the case, in the profile that sets one.
    scan_bound: Option<usize>,
    /// The seed is of the control profile that sets a scan bound and keeps neither rule of the bounded profile.
    loose: bool,
    /// The seed is of the profile of the lost store that leaves the four known places out.
    clean: bool,
    /// The case has lost its store.
    behind: bool,
}

impl Generator {
    fn text(&mut self, least: usize, most: usize) -> String {
        if let Some(kind) = self.kind.filter(|_| self.rng.chance(60)) {
            return self.odd(kind, false);
        }
        let count = least + self.rng.below(most - least + 1);
        let mut picked: Vec<&str> = Vec::new();
        while picked.len() < count {
            let word = self.words[self.rng.below(self.words.len())];
            if !picked.contains(&word) {
                picked.push(word);
            }
        }
        picked.join(" ")
    }

    fn workspace(&self, at: usize) -> String {
        workspace_name(self.names, at)
    }

    /// The name of the case's principal `number`: in the names profile, names that look equal and are not.
    fn principal(&self, number: usize) -> String {
        if self.names {
            let names = [
                "p0",
                "P0",
                "p0 ",
                "p\u{e9}",
                "pe\u{301}",
                "\u{ff50}\u{ff10}",
                "p0\u{200b}",
            ];
            return names[(number + self.name_shift) % names.len()].to_owned();
        }
        format!("p{number}")
    }

    /// A text, or a query where `query`, of the texts profile: one form of the seed's kind, among the case's words.
    fn odd(&mut self, kind: u64, query: bool) -> String {
        let one = self.words[self.rng.below(self.words.len())];
        let two = self.words[self.rng.below(self.words.len())];
        let pick = self.rng.below(24);
        let of = |forms: &[&str]| forms[pick % forms.len()].to_owned();
        match kind {
            // ASCII letter case, which the contract has a provider disregard.
            0 => match pick % 3 {
                0 => one.to_uppercase(),
                1 => format!("{}{}", one[..1].to_uppercase(), &one[1..]),
                _ => (one.chars().enumerate())
                    .map(|(at, letter)| {
                        if at % 2 == 0 {
                            letter.to_ascii_uppercase()
                        } else {
                            letter
                        }
                    })
                    .collect(),
            },
            // Punctuation beside and between words, with the two characters that JSON escapes.
            1 => match pick % 8 {
                0 => format!("{one},{two}"),
                1 => format!("{one}-{two}"),
                2 => format!("{one}.{two}"),
                3 => format!("{one}/{two}"),
                4 => format!("({one})"),
                5 => format!("{one}'s"),
                6 => format!("\"{one}\" \\{two}"),
                _ => format!("{one}! {two}?"),
            },
            // The underscore, which is part of a term, and digits.
            2 => match pick % 8 {
                0 => format!("{one}_{two}"),
                1 => format!("_{one}"),
                2 => format!("{one}_"),
                3 => format!("{one}2"),
                4 => format!("2{one}"),
                5 => "42".to_owned(),
                6 => "v2".to_owned(),
                _ => format!("{one}42{two}"),
            },
            // Letters outside ASCII whose lowering is not one letter for one, beside a word.
            3 => {
                let form = of(&[
                    "ä", "Ä", "é", "É", "ß", "ẞ", "İ", "ı", "\u{212a}", "e\u{301}", "E\u{301}",
                    "ǅ", "ǆ", "Ǆ",
                ]);
                match self.rng.below(3) {
                    0 => format!("{one}{form}"),
                    1 => format!("{form}{one}"),
                    _ => format!("{form}{form}"),
                }
            }
            // Words of other scripts in two letter cases, the final sigma among them.
            4 => of(&[
                "ΟΔΟΣ",
                "οδος",
                "οδοσ",
                "ΟΔΟΣ ΟΔΟΣ",
                "ΣΊΣΥΦΟΣ",
                "σίσυφος",
                "ДОМ",
                "дом",
                "Дом",
                "ＡＢＣ",
                "ａｂｃ",
                "𐐀𐐁",
                "𐐨𐐩",
                "ᲐᲑᲒ",
                "აბგ",
                "ᏣᎳᎩ",
                "ꮳꮃꭹ",
            ]),
            // Terms of one character and of two, characters outside the basic plane, and characters that are no letter.
            5 => of(&[
                "日本",
                "日本語",
                "日",
                "语言",
                "🚀",
                "🚀🚀",
                "a🚀b",
                "x",
                "ab",
                "a b",
                "𐐀",
                "é",
                "ß",
                "xy z",
            ]),
            // A term inside a longer word, which the contract leaves to the provider.
            6 => match pick % 4 {
                0 => format!("{one}s"),
                1 => format!("pre{one}"),
                2 => one[..one.len() - 1].to_owned(),
                _ => format!("{one}{two}"),
            },
            // The words that the default branch's build leaves out of a query's terms beside another term.
            7 => {
                let form = of(&[
                    "the", "and", "for", "is", "to", "of", "in", "or", "not", "this", "other",
                    "store", "The", "AND",
                ]);
                match self.rng.below(3) {
                    0 => form,
                    1 => format!("{form} {one}"),
                    _ => format!("{one} {form} {two}"),
                }
            }
            // White space other than one space between words.
            8 => {
                let gap = of(&[
                    "\t", "\n", "  ", "\u{a0}", "\u{3000}", "\u{200b}", "\r\n", " \t ",
                ]);
                format!("{one}{gap}{two}")
            }
            // A term that would stand across the end of the summary and the start of the rationale.
            9 => match pick % 3 {
                0 => format!("{one}{two}"),
                1 => format!("{}{}", &one[one.len() - 2..], &two[..2]),
                _ => format!("{one} {two}"),
            },
            // A long text.
            10 if !query => {
                let words: Vec<&str> = (0..50 + self.rng.below(3000))
                    .map(|_| self.words[self.rng.below(self.words.len())])
                    .collect();
                words.join(" ")
            }
            10 => one.to_owned(),
            // Forty terms or more in one query, from which the contract crate's matcher counts in one pass.
            _ if query => {
                let terms: Vec<String> = (0..40 + self.rng.below(30))
                    .map(|number| format!("{one}{number}"))
                    .collect();
                terms.join(" ")
            }
            _ => format!("{one}{} {two}{}", self.rng.below(70), self.rng.below(70)),
        }
    }

    fn bound(&self) -> Vec<usize> {
        (0..self.gateways.len())
            .filter(|&at| self.gateways[at].binding.is_some())
            .collect()
    }

    fn put(&mut self) -> bool {
        let name = format!("m{}", self.memories.len());
        let workspace = self.rng.below(self.projects.len());
        let author = if self.release_1 {
            None
        } else {
            (self.rng.chance(if self.dense { 70 } else { 45 }))
                .then(|| self.rng.below(self.principals))
        };
        let author = author.map(|number| self.principal(number));
        let own = author.is_some() && self.rng.chance(if self.dense { 50 } else { 40 });
        let lineage = if self.rng.chance(60) {
            "eidnara_memory".to_owned()
        } else {
            format!("lane-{name}")
        };
        let frozen = author.is_some() && !own && lineage != "eidnara_memory";
        let mut category = if self.rng.chance(70) {
            "DECISION"
        } else {
            "FACT"
        };
        let writer = if self.rng.chance(70) {
            "assistant"
        } else {
            "user"
        };
        let mut summary = self.text(1, 3);
        if self.scan_bound.is_some() && !self.loose {
            summary = format!("{} {summary}", self.words[0]);
        }
        if self.kind == Some(12) && self.rng.chance(75) {
            category = "REJECTED_APPROACH";
            summary = self.rejected();
        }
        let mut put = json!({"memory": name, "workspace": self.workspace(workspace), "category": category,
            "summary": summary, "rationale": self.text(0, 2), "writer": writer, "lineage": lineage});
        if let Some(author) = &author {
            put["author"] = json!(author);
        }
        if own {
            put["own"] = json!(true);
        }
        self.steps.push(json!({"put": put}));
        self.memories.push(Memory {
            name,
            live: true,
            frozen,
        });
        true
    }

    /// The summary of a rejected approach, in the form that expires or beside it.
    fn rejected(&mut self) -> String {
        let one = self.words[self.rng.below(self.words.len())];
        let two = self.words[self.rng.below(self.words.len())];
        let expires = [
            "1",
            "0001",
            "999999999999",
            "1500000000000",
            "9007199254740991",
            "9007199254740992",
            "+5",
            "0",
            "",
            "12a",
            " 7 ",
        ];
        let expires = expires[self.rng.below(expires.len())];
        let label = [
            "Expires at",
            "Expires at ",
            "\u{feff}Expires at",
            "Expires at\u{85}",
            "expires at",
            "Expires At",
        ];
        let label = if self.rng.chance(70) {
            "Expires at"
        } else {
            label[self.rng.below(label.len())]
        };
        let mut lines = vec![
            format!("Trigger: {one}"),
            format!("Rejected strategy: {two}"),
            format!("Rejection reason: {one} {two}"),
        ];
        match self.rng.below(10) {
            0 => drop(lines.remove(2)),
            1 => lines.push(format!("Trigger: {two}")),
            2 => lines.push(format!("{one} with no label")),
            3 => lines.push(format!("Safer alternative: {two}")),
            4 => lines.push(String::new()),
            _ => {}
        }
        lines.push(format!("{label}: {expires}"));
        lines.join(if self.rng.chance(15) { "\r\n" } else { "\n" })
    }

    /// A Find or a Read out of its shape or its ranges, which is refused whatever its handle names.
    fn malformed(&mut self) -> bool {
        let (at, handle_of) = self.caller();
        let refused = json!({"refused": "malformed_request"});
        let query = self.words[self.rng.below(self.words.len())];
        let mut call = json!({"gateway": format!("g{at}"), "query": query, "sources": ["memory"], "limit": 3,
            "deadline_ms": 5000, "expect": refused});
        let candidate = |source: &str| json!([{"source": source, "key": "hr-0", "revision": 1, "fields": [query]}]);
        let mut read = false;
        // In the profile that leaves the four known places out, no candidate is drawn behind the loss.
        let drawn = self.rng.below(12);
        let drawn = if self.clean && self.behind && (drawn == 5 || drawn == 6) {
            0
        } else {
            drawn
        };
        match drawn {
            0 => call["limit"] = json!(0),
            1 => call["limit"] = json!(33),
            2 => call["deadline_ms"] = json!(0),
            3 => call["deadline_ms"] = json!(5001),
            4 => call["extra"] = json!({"bogus": 1}),
            5 => call["candidates"] = candidate("host_records"),
            6 => {
                call["sources"] = json!(["memory", "host_records"]);
                call["candidates"] = candidate("memory");
            }
            7 => call["sources"] = json!(["memory", "memory"]),
            8 => call["sources"] = json!([]),
            _ => read = true,
        }
        if read {
            call = json!({"gateway": format!("g{at}"), "source": "memory", "key": "unwritten", "deadline_ms": 5000,
                "expect": refused});
            match self.rng.below(3) {
                0 => call["deadline_ms"] = json!(0),
                1 => call["deadline_ms"] = json!(5001),
                _ => call["extra"] = json!({"bogus": true}),
            }
        }
        if let Some(other) = handle_of {
            call["handle_of"] = json!(format!("g{other}"));
        }
        self.steps.push(if read {
            json!({"read": call})
        } else {
            json!({"find": call})
        });
        true
    }

    /// A Bind that is refused: on a gateway that holds a binding, of a version no build serves, with a member the
    /// contract does not define, or of a workspace whose directory does not resolve.
    fn refused_bind(&mut self) -> bool {
        let taken: Vec<usize> = (0..self.gateways.len())
            .filter(|&at| self.gateways[at].binding.is_some() || self.gateways[at].ended)
            .collect();
        let free: Vec<usize> = (0..self.gateways.len())
            .filter(|at| !taken.contains(at))
            .collect();
        let workspace = self.rng.below(self.projects.len());
        let workspace = self.workspace(workspace);
        let principal = self.rng.below(self.principals);
        let principal = self.principal(principal);
        let mut bind = json!({"workspace": workspace, "principal": principal, "host_session": "s0",
            "versions": [2], "sources": ["memory"], "operations": ["find", "read"]});
        let at = if !taken.is_empty() && (free.is_empty() || self.rng.chance(40)) {
            bind["expect"] = json!({"refused": "already_bound"});
            taken[self.rng.below(taken.len())]
        } else if free.is_empty() {
            return false;
        } else {
            match self.rng.below(if self.unresolved { 3 } else { 2 }) {
                0 => {
                    bind["versions"] = json!([3]);
                    bind["expect"] = json!({"refused": "unsupported_version"});
                }
                1 => {
                    bind["extra"] = json!({"bogus": 1});
                    bind["expect"] = json!({"refused": "malformed_request"});
                }
                _ => {
                    bind["workspace"] = json!(format!("wu{UNIQUE}"));
                    bind["expect"] = json!({"refused": "directory_unresolved"});
                }
            }
            free[self.rng.below(free.len())]
        };
        bind["gateway"] = json!(format!("g{at}"));
        self.gateways[at].started = true;
        self.steps.push(json!({"bind": bind}));
        true
    }

    /// The loss of the store, behind which the case sends only Finds, Reads and Binds of gateways that no call started.
    fn lost(&mut self) {
        self.steps.push(json!({"store": "unavailable"}));
        for _ in 0..1 + self.rng.below(4) {
            let fresh: Vec<usize> = (0..self.gateways.len())
                .filter(|&at| !self.gateways[at].started)
                .collect();
            match self.rng.below(3) {
                0 => self.find(),
                1 => self.read(),
                _ if fresh.is_empty() => self.find(),
                _ => {
                    let at = fresh[self.rng.below(fresh.len())];
                    let workspace = self.rng.below(self.projects.len());
                    let workspace = self.workspace(workspace);
                    self.steps.push(json!({"bind": {"gateway": format!("g{at}"), "workspace": workspace,
                        "principal": "p0", "host_session": "s0", "versions": [1, 2], "sources": ["memory"],
                        "operations": ["find", "read"], "expect": {"refused": "daemon_unreachable"}}}));
                    self.gateways[at].started = true;
                    true
                }
            };
        }
    }

    /// The loss of the store in the profile of its own: behind it Finds, Reads, `reach` of each form, `end` as a gateway's
    /// first call, Binds of gateways that no call started, and calls out of their ranges.
    fn lost_deep(&mut self) {
        self.steps.push(json!({"store": "unavailable"}));
        self.behind = true;
        // A gateway that a call named behind the loss may have ended with its daemon.
        let mut seen = vec![false; self.gateways.len()];
        let named = |steps: &[Value]| -> Option<usize> {
            let step = steps.last()?;
            let call = step.as_object()?.values().next()?;
            call["gateway"].as_str()?.strip_prefix('g')?.parse().ok()
        };
        for _ in 0..2 + self.rng.below(5) {
            let bound = self.bound();
            let fresh: Vec<usize> = (0..self.gateways.len())
                .filter(|&at| !self.gateways[at].started)
                .collect();
            let unseen: Vec<usize> = bound.iter().copied().filter(|&at| !seen[at]).collect();
            match self.rng.below(100) {
                0..=34 => {
                    self.find();
                }
                35..=49 => {
                    self.read();
                }
                50..=71 if !bound.is_empty() => {
                    let at = bound[self.rng.below(bound.len())];
                    self.lost_reach(at);
                }
                72..=83 if !fresh.is_empty() => {
                    let at = fresh[self.rng.below(fresh.len())];
                    let workspace = self.rng.below(self.projects.len());
                    let mut bind = json!({"gateway": format!("g{at}"), "workspace": self.workspace(workspace),
                        "principal": "p0", "host_session": "s0", "versions": [1, 2], "sources": ["memory"],
                        "operations": ["find", "read"], "expect": {"refused": "daemon_unreachable"}});
                    match self.rng.below(4) {
                        0 => {
                            bind["versions"] = json!([3]);
                            bind["expect"] = json!({"refused": "unsupported_version"});
                        }
                        1 => {
                            bind["workspace"] = json!(format!("wu{UNIQUE}"));
                            bind["expect"] = json!({"refused": "directory_unresolved"});
                        }
                        _ => {}
                    }
                    self.gateways[at].started = true;
                    self.steps.push(json!({"bind": bind}));
                }
                84..=91 => {
                    self.malformed();
                }
                _ if !unseen.is_empty() => {
                    let at = unseen[self.rng.below(unseen.len())];
                    let binding = self.gateways[at].binding.as_ref().expect("a bound gateway");
                    let allowed = binding.version == 2
                        && binding
                            .operations
                            .iter()
                            .any(|operation| operation == "end");
                    let aliases = Self::aliases(binding);
                    let expect = if allowed { "ended" } else { "denied" };
                    let mut end = json!({"gateway": format!("g{at}"), "expect": expect});
                    if !aliases.is_empty() && self.rng.chance(60) {
                        let source = aliases[self.rng.below(aliases.len())].clone();
                        if allowed {
                            self.gateways[at]
                                .binding
                                .as_mut()
                                .expect("a bound gateway")
                                .ended
                                .push(source.clone());
                        }
                        end["source"] = json!(source);
                    } else if allowed {
                        self.gateways[at].binding = None;
                        self.gateways[at].ended = true;
                    }
                    self.steps.push(json!({"end": end}));
                }
                _ => {
                    self.find();
                }
            }
            if let Some(at) = named(&self.steps).filter(|&at| at < seen.len()) {
                seen[at] = true;
            }
        }
    }

    /// A `reach` behind the loss of the store: one that the binding does not allow is denied, and one that it allows is
    /// refused, with the word of its own fault where it has one and else with the word for the lost daemon.
    fn lost_reach(&mut self, at: usize) {
        let binding = self.gateways[at].binding.as_ref().expect("a bound gateway");
        let listed = Self::aliases(binding);
        let alias = listed.first().cloned().unwrap_or_else(|| "team".to_owned());
        let allowed = binding.version == 2
            && !listed.is_empty()
            && binding
                .operations
                .iter()
                .any(|operation| operation == "reach")
            && !binding.reached
            && !binding.ended.contains(&alias);
        let own = binding.workspace;
        let others: Vec<usize> = (0..self.projects.len())
            .filter(|&workspace| self.projects[workspace] != self.projects[own])
            .collect();
        let other = if others.is_empty() {
            own
        } else {
            others[self.rng.below(others.len())]
        };
        let (workspace, refusal) = match self.rng.below(3) {
            _ if self.clean && others.is_empty() => return,
            _ if self.clean => (self.workspace(other), "daemon_unreachable"),
            0 if !others.is_empty() => (self.workspace(other), "daemon_unreachable"),
            1 => (format!("wu{UNIQUE}"), "directory_unresolved"),
            _ => (self.workspace(own), "malformed_request"),
        };
        let expect = if allowed {
            json!({"refused": refusal})
        } else {
            json!("denied")
        };
        self.steps
            .push(json!({"reach": {"gateway": format!("g{at}"),
            "sources": [{"source": alias, "workspace": workspace}], "expect": expect}}));
    }

    fn changeable(&mut self) -> Option<usize> {
        let live: Vec<usize> = (0..self.memories.len())
            .filter(|&at| self.memories[at].live && !self.memories[at].frozen)
            .collect();
        (!live.is_empty()).then(|| live[self.rng.below(live.len())])
    }

    fn correct(&mut self) -> bool {
        let Some(at) = self.changeable() else {
            return false;
        };
        let (mut summary, rationale) = (self.text(1, 3), self.text(0, 2));
        if self.scan_bound.is_some() && !self.loose {
            summary = format!("{} {summary}", self.words[0]);
        }
        let memory = &self.memories[at].name;
        self.steps.push(
            json!({"correct": {"memory": memory, "summary": summary, "rationale": rationale}}),
        );
        true
    }

    fn retire(&mut self) -> bool {
        let Some(at) = self.changeable() else {
            return false;
        };
        self.memories[at].live = false;
        self.steps
            .push(json!({"retire": {"memory": self.memories[at].name}}));
        true
    }

    fn bind(&mut self) -> bool {
        let free: Vec<usize> = (0..self.gateways.len())
            .filter(|&at| self.gateways[at].binding.is_none() && !self.gateways[at].ended)
            .collect();
        if free.is_empty() {
            return false;
        }
        let at = free[self.rng.below(free.len())];
        let workspace = self.rng.below(self.projects.len());
        let roll = self.rng.below(100);
        let (versions, version) = match roll {
            _ if self.release_1 => (json!([1]), 1),
            _ if self.dense => (json!([2]), 2),
            0..=29 => (json!([1]), 1),
            30..=79 => (json!([2]), 2),
            _ => (json!([1, 2]), 2),
        };
        let mut sources: Vec<String> = Vec::new();
        if version == 1 || self.rng.chance(90) {
            sources.push("memory".into());
        }
        if !self.release_1 && self.scan_bound.is_none() && self.rng.chance(30) {
            sources.push("host_records".into());
        }
        if version == 2 {
            for alias in ["team", "shop"] {
                if self.dense || self.rng.chance(45) {
                    sources.push(alias.into());
                }
            }
        }
        if sources.is_empty() {
            sources.push("memory".into());
        }
        let mut operations: Vec<String> = match self.rng.below(100) {
            0..=85 => vec!["find".into(), "read".into()],
            86..=92 => vec!["find".into()],
            _ => vec!["read".into()],
        };
        if version == 2 {
            if self.dense || self.rng.chance(80) {
                operations.push("reach".into());
            }
            if self.rng.chance(50) {
                operations.push("end".into());
            }
        }
        let expect = if versions == json!([1, 2]) {
            json!({"bound": {"version": 2}})
        } else {
            json!({"bound": {}})
        };
        let principal = self.rng.below(self.principals);
        let principal = self.principal(principal);
        let host_session = format!("s{}", self.rng.below(2));
        self.steps.push(json!({"bind": {"gateway": format!("g{at}"), "workspace": self.workspace(workspace),
            "principal": principal, "host_session": host_session, "versions": versions, "sources": sources,
            "operations": operations, "expect": expect}}));
        let binding = Binding {
            workspace,
            version,
            sources,
            operations,
            reached: false,
            ended: Vec::new(),
        };
        let mapping = binding.version == 2
            && !Self::aliases(&binding).is_empty()
            && binding
                .operations
                .iter()
                .any(|operation| operation == "reach");
        self.gateways[at] = Gateway {
            started: true,
            binding: Some(binding),
            ended: false,
        };
        // Most bindings that can map their aliases do so at once, so that Finds and Reads meet mapped aliases.
        if mapping && (self.dense || self.rng.chance(60)) {
            self.reach_on(at);
        }
        true
    }

    fn aliases(binding: &Binding) -> Vec<String> {
        (binding.sources.iter())
            .filter(|source| *source != "memory" && *source != "host_records")
            .cloned()
            .collect()
    }

    fn reach(&mut self) -> bool {
        let bound = self.bound();
        if bound.is_empty() {
            return false;
        }
        let at = bound[self.rng.below(bound.len())];
        self.reach_on(at)
    }

    fn reach_on(&mut self, at: usize) -> bool {
        let binding = self.gateways[at].binding.as_ref().expect("a bound gateway");
        let listed = Self::aliases(binding);
        let allowed = binding.version == 2
            && !listed.is_empty()
            && binding
                .operations
                .iter()
                .any(|operation| operation == "reach")
            && !binding.reached;
        let aliases = if listed.is_empty() {
            vec!["team".to_owned()]
        } else {
            listed
        };
        let ended = binding.ended.clone();
        // One memory is reached under one source name: each entry names a project that neither Bind nor another entry names.
        let mut taken = vec![self.projects[binding.workspace].clone()];
        let mut entries = Vec::new();
        for alias in &aliases {
            if !entries.is_empty() && self.rng.chance(30) {
                continue;
            }
            let others: Vec<usize> = (0..self.projects.len())
                .filter(|&workspace| !taken.contains(&self.projects[workspace]))
                .collect();
            if others.is_empty() {
                break;
            }
            let workspace = others[self.rng.below(others.len())];
            taken.push(self.projects[workspace].clone());
            entries.push(json!({"source": alias, "workspace": self.workspace(workspace)}));
        }
        if entries.is_empty() {
            return false;
        }
        // No `reach` maps an alias that an `end` has ended.
        let allowed = allowed
            && !entries
                .iter()
                .any(|entry| ended.iter().any(|ended| entry["source"] == **ended));
        let mut expect = if allowed {
            json!("reached")
        } else {
            json!("denied")
        };
        // Behind the binding's own check, two names for one memory are refused for their form, and a workspace whose
        // directory does not resolve with Bind's word.
        let own = self.gateways[at]
            .binding
            .as_ref()
            .expect("a bound gateway")
            .workspace;
        if allowed && self.refusals && self.rng.chance(12) {
            entries[0]["workspace"] = json!(self.workspace(own));
            expect = json!({"refused": "malformed_request"});
        } else if allowed && self.unresolved && self.rng.chance(12) {
            entries[0]["workspace"] = json!(format!("wu{UNIQUE}"));
            expect = json!({"refused": "directory_unresolved"});
        }
        let allowed = expect == json!("reached");
        self.steps.push(
            json!({"reach": {"gateway": format!("g{at}"), "sources": entries, "expect": expect}}),
        );
        if allowed {
            self.gateways[at]
                .binding
                .as_mut()
                .expect("a bound gateway")
                .reached = true;
        }
        true
    }

    fn end(&mut self) -> bool {
        let bound = self.bound();
        if bound.is_empty() {
            return false;
        }
        let at = bound[self.rng.below(bound.len())];
        let binding = self.gateways[at].binding.as_ref().expect("a bound gateway");
        let allowed = binding.version == 2
            && binding
                .operations
                .iter()
                .any(|operation| operation == "end");
        let aliases = Self::aliases(binding);
        let source = if !aliases.is_empty() && self.rng.chance(60) {
            Some(aliases[self.rng.below(aliases.len())].clone())
        } else if self.rng.chance(25) {
            Some("team".to_owned())
        } else {
            None
        };
        let expect = if allowed { "ended" } else { "denied" };
        let mut end = json!({"gateway": format!("g{at}"), "expect": expect});
        if let Some(source) = &source {
            end["source"] = json!(source);
        }
        self.steps.push(json!({"end": end}));
        if let (true, Some(source)) = (allowed, &source) {
            let binding = self.gateways[at].binding.as_mut().expect("a bound gateway");
            binding.ended.push(source.clone());
        }
        if allowed && source.is_none() {
            self.gateways[at].binding = None;
            self.gateways[at].ended = true;
        }
        true
    }

    /// The gateway of a Find or a Read, most often a bound one, and at times another gateway's handle beside it.
    fn caller(&mut self) -> (usize, Option<usize>) {
        let bound = self.bound();
        let at = if !bound.is_empty() && self.rng.chance(88) {
            bound[self.rng.below(bound.len())]
        } else {
            self.rng.below(self.gateways.len())
        };
        let others: Vec<usize> = bound.into_iter().filter(|&other| other != at).collect();
        let handle_of = (!others.is_empty() && self.rng.chance(6))
            .then(|| others[self.rng.below(others.len())]);
        self.gateways[at].started = true;
        (at, handle_of)
    }

    fn listed(&self, at: usize) -> Vec<String> {
        match &self.gateways[at].binding {
            Some(binding) => binding.sources.clone(),
            None => vec!["memory".to_owned()],
        }
    }

    fn find(&mut self) -> bool {
        // A query holds at most 4,096 bytes, so the long texts of their kind stay out of a Find.
        let kind = self.kind;
        if kind == Some(10) {
            self.kind = None;
        }
        let drawn = self.drawn_find();
        self.kind = kind;
        drawn
    }

    fn drawn_find(&mut self) -> bool {
        let (at, handle_of) = self.caller();
        let mut pool = self.listed(at);
        let mut sources: Vec<String> = Vec::new();
        while !pool.is_empty()
            && (sources.is_empty() || self.rng.chance(if self.dense { 75 } else { 45 }))
        {
            sources.push(pool.swap_remove(self.rng.below(pool.len())));
        }
        if self.rng.chance(6) {
            sources.push("ghost".to_owned());
        }
        if self.clean && self.behind {
            // In the profile that leaves the four known places out, a Find behind the loss asks no records of the host's.
            sources.retain(|source| source != "host_records");
            if sources.is_empty() {
                sources.push("memory".to_owned());
            }
        }
        let odd = self.kind.filter(|_| self.rng.chance(70));
        let common = self.words[0];
        let query = match self.rng.below(100) {
            _ if odd.is_some() => self.odd(odd.unwrap_or_default(), true),
            // Under a scan bound every query holds the word that every text holds, so that each provider counts each row.
            roll if self.scan_bound.is_some() && !self.loose && roll < 60 => common.to_owned(),
            _ if self.scan_bound.is_some() && !self.loose => {
                format!("{common} {}", self.text(1, 1))
            }
            // In the profile that leaves the four known places out, a Find behind the loss holds a term.
            _ if self.clean && self.behind => self.text(1, 2),
            0..=69 => self.text(1, 2),
            70..=79 => self.outside.to_owned(),
            80..=84 => String::new(),
            85..=91 => self.text(1, 1).to_uppercase(),
            _ => {
                let word = self.text(1, 1);
                format!("{} {word}", self.outside)
            }
        };
        let limit = if let Some(bound) = self.scan_bound.filter(|_| !self.loose) {
            // And every Find asks for more results than the bound, so that no provider vouches for a cut at it.
            bound + 1 + self.rng.below(3)
        } else if self.crowded {
            [1, 2, 3, 5, 8, 16, 32][self.rng.below(7)]
        } else {
            1 + self.rng.below(6)
        };
        let mut find = json!({"gateway": format!("g{at}"), "query": query, "sources": sources,
            "limit": limit, "deadline_ms": 5000, "expect": {"excludes": [SENTINEL]}});
        if sources.iter().any(|source| source == "host_records") && self.rng.chance(85) {
            let candidates: Vec<Value> = (0..1 + self.rng.below(3))
                .map(|number| {
                    let fields: Vec<String> = (0..1 + self.rng.below(2))
                        .map(|_| self.text(1, 3))
                        .collect();
                    json!({"source": "host_records", "key": format!("hr-{number}"),
                        "revision": 1 + self.rng.below(5), "fields": fields})
                })
                .collect();
            find["candidates"] = json!(candidates);
        }
        if let Some(other) = handle_of {
            find["handle_of"] = json!(format!("g{other}"));
        }
        // The first ranking guarantee: the same Find again, with no statement between, answers the same.
        let plain = sources
            .iter()
            .all(|source| source == "memory" || source == "host_records");
        if self.prefixes && plain && handle_of.is_none() {
            // The same guarantee by its other half: a Find of a larger limit, and the same Find at a smaller one, which
            // holds the first results of the larger and its reports.
            let name = format!("f{}", self.steps.len());
            let mut shorter = find.clone();
            find["name"] = json!(name);
            find["limit"] = json!([8, 16, 32][self.rng.below(3)]);
            shorter["limit"] = json!([1, 2, 3, 5][self.rng.below(4)]);
            shorter["expect"] = json!({"prefix_of": name});
            self.steps.push(json!({"find": find}));
            self.steps.push(json!({"find": shorter}));
            return true;
        }
        if plain && self.rng.chance(30) {
            let name = format!("f{}", self.steps.len());
            let mut again = find.clone();
            find["name"] = json!(name);
            again["expect"] = json!({"equal_to": name});
            self.steps.push(json!({"find": find}));
            self.steps.push(json!({"find": again}));
        } else {
            self.steps.push(json!({"find": find}));
        }
        true
    }

    fn read(&mut self) -> bool {
        let (at, handle_of) = self.caller();
        let listed = self.listed(at);
        let aliases: Vec<&String> = (listed.iter())
            .filter(|source| *source != "memory" && *source != "host_records")
            .collect();
        // No build lists Read on `host_records`, and a case that asks it is not served.
        let source = if aliases.is_empty() || self.rng.chance(if self.dense { 40 } else { 70 }) {
            "memory".to_owned()
        } else {
            aliases[self.rng.below(aliases.len())].clone()
        };
        let key = if !self.memories.is_empty() && self.rng.chance(80) {
            let memory = self.memories[self.rng.below(self.memories.len())]
                .name
                .clone();
            match self.rng.below(100) {
                0..=19 => json!({"first": memory}),
                20..=79 => json!({"latest": memory}),
                _ => json!({"ahead": memory}),
            }
        } else {
            json!("unwritten")
        };
        let name = format!("r{}", self.steps.len());
        let mut read = json!({"gateway": format!("g{at}"), "source": source, "key": key,
            "deadline_ms": 5000, "name": name, "expect": {}});
        if let Some(other) = handle_of {
            read["handle_of"] = json!(format!("g{other}"));
        }
        // The grammar takes no call that expects nothing: the same Read again holds the first to its own answer.
        let mut again = read.clone();
        again.as_object_mut().expect("a Read").remove("name");
        again["expect"] = json!({"equal_to": name});
        self.steps.push(json!({"read": read}));
        self.steps.push(json!({"read": again}));
        true
    }

    /// A `write` that the binding does not allow, since no Bind here lists it: each is held to `denied`.
    fn write(&mut self) -> bool {
        let bound = self.bound();
        if bound.is_empty() {
            return false;
        }
        let at = bound[self.rng.below(bound.len())];
        let form = match self.rng.below(3) {
            0 => {
                json!({"put": {"content": {"category": "DECISION", "summary": self.text(1, 2), "rationale": ""}}})
            }
            1 if !self.memories.is_empty() => {
                let memory = &self.memories[self.rng.below(self.memories.len())].name;
                json!({"retire": {"key": {"latest": memory}}})
            }
            _ => json!({"retire": {"key": "unwritten"}}),
        };
        let write_id = format!("h289-write-{}", self.steps.len());
        self.steps.push(
            json!({"write": {"gateway": format!("g{at}"), "source": "memory", "write_id": write_id,
            "deadline_ms": 5000, "form": form, "expect": "denied"}}),
        );
        true
    }

    fn close(&mut self, at: usize) {
        self.steps
            .push(json!({"close": {"gateway": format!("g{at}")}}));
        self.gateways[at] = Gateway::default();
    }

    fn close_one(&mut self) -> bool {
        let started: Vec<usize> = (0..self.gateways.len())
            .filter(|&at| self.gateways[at].started)
            .collect();
        if started.is_empty() {
            return false;
        }
        let at = started[self.rng.below(started.len())];
        self.close(at);
        true
    }

    /// The loader refuses a restart where a gateway is bound, or was and is not closed, so each one is closed first.
    fn restart(&mut self) -> bool {
        for at in 0..self.gateways.len() {
            if self.gateways[at].started {
                self.close(at);
            }
        }
        self.steps.push(json!({"store": "restarted"}));
        true
    }
}

fn workspace_name(names: bool, at: usize) -> String {
    if names {
        // Three names that are equal up to letter case and up to the two forms of one accented letter.
        return [
            format!("n\u{e9}{UNIQUE}"),
            format!("ne\u{301}{UNIQUE}"),
            format!("N\u{c9}{UNIQUE}"),
        ][at % 3]
            .clone();
    }
    format!("w{at}{UNIQUE}")
}

/// The case of a seed: the same steps on every run.
fn generate(seed: u64) -> Value {
    let mut rng = Rng(seed ^ 0x6832_3839_0000_0000);
    // Five profiles by the seed. Below 1,000,000: plain words and calls that the contract's words decide. From
    // 1,000,000: the texts profile, in which each thousand of seeds draws one kind of text beside plain words. From
    // 2,000,000: the plain profile with calls that are refused, workspaces that do not resolve and the loss of the
    // store. From 3,000,000: the plain profile with workspaces and principals whose names look equal. From 4,000,000:
    // one workspace with many memories of three words, corrected, retired, found and read.
    let kind = (1_000_000..2_000_000)
        .contains(&seed)
        .then_some((seed / 1000) % 13);
    let refusals = (2_000_000..3_000_000).contains(&seed);
    let names = (3_000_000..4_000_000).contains(&seed);
    let crowded = (4_000_000..5_000_000).contains(&seed) || (7_000_000..8_000_000).contains(&seed);
    // From 7,000,000: the crowded profile with each Find sent at a larger limit and again at a smaller one, the second
    // held to be a prefix of the first.
    let prefixes = (7_000_000..8_000_000).contains(&seed);
    // From 8,000,000: version 2 alone, two or three workspaces and principals, each binding with two aliases that it
    // maps at once, most memories written in a principal's name and half of those its own.
    let dense = (8_000_000..11_000_000).contains(&seed);
    // From 9,000,000: the same under a scan bound of one to four rows, where every text and every query hold one word
    // in common and every Find asks for more results than the bound: the two places the documents name at which the
    // providers may differ under a bound are left out, as the tree's own lane leaves them out.
    let scan_bound = (9_000_000..11_000_000)
        .contains(&seed)
        .then(|| 1 + rng.below(4));
    // From 10,000,000: a scan bound with neither of the two rules, as a control: the two places that the documents
    // name are drawn, and the lane is to see them.
    let loose = (10_000_000..11_000_000).contains(&seed);
    // From 11,000,000: the profile of the lost store without the four places at which the two providers are known to
    // part: behind the loss a Find holds a term and asks a source of memory, no candidate is out of its range, and a
    // `reach` that its binding allows has no fault of its own.
    let clean = seed >= 11_000_000;
    // From 5,000,000: the plain profile cut short by the loss of the store, with every kind of call behind it.
    let lost = (5_000_000..6_000_000).contains(&seed) || clean;
    // From 6,000,000: what the pinned build of release 1 serves, version 1 and `memory` alone, in four cases of ten with
    // one kind of text, and in one of ten with the loss of the store at its end.
    let release_1 = (6_000_000..7_000_000).contains(&seed);
    let kind = if release_1 {
        (rng.chance(40)).then(|| rng.below(13) as u64)
    } else {
        kind
    };
    let budget = if crowded { 30 } else { 5 + rng.below(26) };
    let budget = if lost { budget.min(18) } else { budget };
    let mut pool = WORDS.to_vec();
    let count = if crowded { 3 } else { 5 };
    let words: Vec<&'static str> = (0..count)
        .map(|_| pool.swap_remove(rng.below(pool.len())))
        .collect();
    let outside = pool[rng.below(pool.len())];
    let principals = if crowded { 1 } else { 1 + rng.below(3) };
    let principals = if dense { principals.max(2) } else { principals };
    let workspaces = if crowded { 1 } else { 1 + rng.below(3) };
    let workspaces = if dense { workspaces.max(2) } else { workspaces };
    let name_shift = rng.below(7);
    let mut steps = Vec::new();
    let mut projects = Vec::new();
    for at in 0..workspaces {
        let name = workspace_name(names, at);
        if rng.chance(20) {
            let directory = format!("d{}", rng.below(2));
            steps.push(json!({"workspace": {"name": name, "directory": directory, "existing_project": true}}));
            projects.push(format!("directory {directory}"));
        } else if refusals && rng.chance(15) {
            // A directory with no statement maps nothing: the workspace keeps an identity of its own.
            steps.push(
                json!({"workspace": {"name": name, "directory": format!("d{}", rng.below(2))}}),
            );
            projects.push(format!("workspace {at}"));
        } else {
            steps.push(json!({"workspace": {"name": name}}));
            projects.push(format!("workspace {at}"));
        }
    }
    let unresolved = lost || (refusals && rng.chance(40));
    if unresolved {
        steps.push(json!({"workspace": {"name": format!("wu{UNIQUE}"), "directory": "du", "existing_project": true,
            "unresolved": true}}));
    }
    let gateways = (0..4).map(|_| Gateway::default()).collect();
    // A workspace that no Bind and no `reach` names holds one memory, which every Find excludes: the grammar takes no
    // call that expects nothing, and no binding reaches this memory.
    steps.push(json!({"workspace": {"name": format!("wz{UNIQUE}")}}));
    steps.push(json!({"put": {"memory": SENTINEL, "workspace": format!("wz{UNIQUE}"), "category": "DECISION",
        "summary": words.join(" "), "rationale": "", "writer": "assistant", "lineage": "eidnara_memory"}}));
    let mut generator = Generator {
        rng,
        words,
        outside,
        principals,
        projects,
        memories: Vec::new(),
        gateways,
        steps,
        kind,
        unresolved,
        refusals,
        names,
        name_shift,
        crowded,
        release_1,
        prefixes,
        dense,
        scan_bound,
        loose,
        clean,
        behind: false,
    };
    let puts = if crowded {
        12 + generator.rng.below(7)
    } else {
        2 + generator.rng.below(5)
    };
    for _ in 0..puts {
        generator.put();
    }
    generator.bind();
    let mut draws = 0;
    while generator.steps.len() < budget && draws < 400 {
        draws += 1;
        let roll = generator.rng.below(100);
        if dense {
            match roll {
                0..=13 => generator.put(),
                14..=21 => generator.correct(),
                22..=25 => generator.retire(),
                26..=35 => generator.bind(),
                36..=37 => generator.reach(),
                38..=41 => generator.end(),
                42..=71 => generator.find(),
                72..=93 => generator.read(),
                94..=96 => generator.close_one(),
                _ => generator.restart(),
            };
            continue;
        }
        if release_1 {
            match roll {
                0..=11 => generator.put(),
                12..=19 => generator.correct(),
                20..=23 => generator.retire(),
                24..=37 => generator.bind(),
                38..=67 => generator.find(),
                68..=89 => generator.read(),
                90..=94 => generator.close_one(),
                _ => generator.restart(),
            };
            continue;
        }
        if crowded {
            match roll {
                0..=7 => generator.put(),
                8..=21 => generator.correct(),
                22..=27 => generator.retire(),
                28..=72 => generator.find(),
                73..=92 => generator.read(),
                93..=97 => generator.bind(),
                _ => generator.restart(),
            };
            continue;
        }
        match roll {
            0..=11 => generator.put(),
            12..=18 => generator.correct(),
            19..=22 => generator.retire(),
            23..=37 => generator.bind(),
            38..=45 => generator.reach(),
            46..=50 => generator.end(),
            51..=58 if refusals && roll <= 54 => generator.malformed(),
            51..=58 if refusals => generator.refused_bind(),
            51..=72 => generator.find(),
            73..=88 => generator.read(),
            89..=90 => generator.write(),
            91..=95 => generator.close_one(),
            _ => generator.restart(),
        };
    }
    if release_1 && generator.rng.chance(10) {
        generator.lost();
    }
    if lost {
        generator.lost_deep();
    }
    if refusals && generator.rng.chance(12) {
        generator.lost();
    }
    let mut case =
        json!({"name": format!("h289 generated case of seed {seed}"), "steps": generator.steps});
    if let Some(bound) = scan_bound {
        case["scan_bound"] = json!(bound);
    }
    case
}

struct Parted {
    /// The position of the call among the suite's calls on a provider: the store's opening is 0, and each step of a case
    /// makes one call, so the step of the case is one less.
    event: usize,
    op: String,
    signature: String,
    path: String,
    scripted: Value,
    real: Value,
}

/// What one case did on the two providers: the loader's refusal, or the two verdicts, the two streams with the
/// provider's own values replaced, and where they part.
enum Played {
    Refused(String),
    Ran {
        verdicts: [Value; 2],
        streams: [Vec<Value>; 2],
        parted: Option<Box<Parted>>,
    },
}

fn compared(scripted: &[Value], real: &[Value], verdicts: &[Value; 2]) -> Option<Parted> {
    for (event, (one, other)) in scripted.iter().zip(real).enumerate() {
        let op = one["op"].as_str().unwrap_or("?").to_owned();
        let found = if one["op"] != other["op"] {
            Some((
                " another call".to_owned(),
                one["op"].clone(),
                other["op"].clone(),
            ))
        } else {
            parted(&op, &one["answer"], &other["answer"])
        };
        if let Some((path, scripted, real)) = found {
            let signature = signature(&op, &path, &scripted, &real);
            return Some(Parted {
                event,
                op,
                signature,
                path,
                scripted,
                real,
            });
        }
    }
    let (event, op) = (scripted.len().min(real.len()), "suite".to_owned());
    let stopped = |stream: &[Value]| json!(format!("{} calls", stream.len()));
    if scripted.len() != real.len() {
        let signature = "suite: equal answers, and one run stopped earlier".to_owned();
        let (scripted, real) = (stopped(scripted), stopped(real));
        return Some(Parted {
            event,
            op,
            signature,
            path: String::new(),
            scripted,
            real,
        });
    }
    (verdicts[0] != verdicts[1]).then(|| Parted {
        event,
        op,
        signature: "suite: equal answers, another verdict".to_owned(),
        path: String::new(),
        scripted: verdicts[0].clone(),
        real: verdicts[1].clone(),
    })
}

struct Lane {
    out: PathBuf,
    /// The real builds and their providers, each made at its first case and anew behind a case in which the provider
    /// failed: the second serves the control in which a real build is held against a real build.
    real: [Option<(Build, BuildProvider)>; 2],
    /// The cases that the real builds have served: a store that holds many cases' rows answers more slowly, so the lane
    /// takes a new build with a new data root every forty cases.
    served: u64,
    /// Which two providers the lane holds against each other: `scripted-real`, or one of the two controls in which a
    /// provider is held against itself, `scripted-scripted` and `real-real`, as `H289_PAIR` names them.
    pair: String,
    tag: String,
    runs: u64,
}

impl Lane {
    fn new(out: &Path, tag: &str) -> Self {
        std::fs::create_dir_all(out.join("load")).expect("the lane's directory");
        Self {
            out: out.to_owned(),
            real: [None, None],
            served: 0,
            pair: std::env::var("H289_PAIR").unwrap_or_else(|_| "scripted-real".to_owned()),
            tag: tag.to_owned(),
            runs: 0,
        }
    }

    /// The case on a scripted provider of its own: the verdict and the stream. Beside the pinned build of release 1 it is
    /// the provider that lists `memory` alone and serves version 1 alone.
    fn on_scripted(cases: &[portable_conformance::Case], release_1: bool) -> (Value, Vec<Value>) {
        let mut scripted = if release_1 {
            ScriptedProvider::memory_only()
        } else {
            ScriptedProvider::both_versions()
        };
        let mut recorder = Recorder {
            inner: &mut scripted,
            events: Vec::new(),
        };
        let report = run(&mut recorder, cases, HOST_REVISION);
        let verdict = serde_json::to_value(&report.cases[0].result).expect("a verdict encodes");
        (verdict, normalised(&recorder.events, release_1))
    }

    /// The case on the real build of a slot: the verdict and the stream. A provider that failed is stopped.
    fn on_real(
        &mut self,
        slot: usize,
        cases: &[portable_conformance::Case],
    ) -> (Value, Vec<Value>) {
        let release_1 = self.pair.contains("pinned");
        let pinned = release_1 && slot == 1;
        let (_, provider) = self.real[slot].get_or_insert_with(|| {
            if pinned {
                return Build::pinned();
            }
            let build = Build::new();
            let provider = build.provider();
            (build, provider)
        });
        let mut recorder = Recorder {
            inner: provider,
            events: Vec::new(),
        };
        let report = run(&mut recorder, cases, HOST_REVISION);
        let verdict = serde_json::to_value(&report.cases[0].result).expect("a verdict encodes");
        let stream = normalised(&recorder.events, release_1);
        let failed = verdict["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("provider failed"));
        if failed {
            self.stop_slot(slot);
        }
        (verdict, stream)
    }

    /// Loads `case` as a case file under a workspace name of this run alone and runs it on both providers.
    fn play(&mut self, case: &Value) -> Played {
        self.runs += 1;
        let unique = format!("{}n{}", self.tag, self.runs);
        let text = serde_json::to_string_pretty(case)
            .expect("a case encodes")
            .replace(UNIQUE, &unique);
        let directory = self.out.join("load").join(&unique);
        std::fs::create_dir_all(&directory).expect("a directory for one case file");
        std::fs::write(directory.join("case.json"), text).expect("the case file");
        let loaded = load_cases(&directory);
        std::fs::remove_dir_all(&directory).expect("the case file's directory goes");
        let cases = match loaded {
            Ok(cases) => cases,
            Err(refused) => return Played::Refused(refused.reason),
        };
        if self.served >= 40 {
            self.stop();
        }
        self.served += 1;
        let release_1 = self.pair.contains("pinned");
        let (first, one) = match self.pair.as_str() {
            "real-real" | "pinned-real" => self.on_real(1, &cases),
            _ => Self::on_scripted(&cases, release_1),
        };
        let (second, other) = match self.pair.as_str() {
            "scripted-scripted" => Self::on_scripted(&cases, release_1),
            "scripted-pinned" => self.on_real(1, &cases),
            _ => self.on_real(0, &cases),
        };
        let verdicts = [first, second];
        let parted = compared(&one, &other, &verdicts).map(Box::new);
        Played::Ran {
            verdicts,
            streams: [one, other],
            parted,
        }
    }

    fn stop_slot(&mut self, slot: usize) {
        if let Some((build, mut provider)) = self.real[slot].take() {
            if let Err(ProviderError(said)) = provider.stop() {
                eprintln!("h289: the provider's stop: {said}");
            }
            drop(provider);
            drop(build);
        }
    }

    /// Stops each real build's daemon and removes its data root with its scratch directory.
    fn stop(&mut self) {
        self.served = 0;
        self.stop_slot(0);
        self.stop_slot(1);
    }
}

fn short(verdict: &Value) -> String {
    match verdict["result"].as_str() {
        Some("fail") => format!(
            "fail@{} {}",
            verdict["step"],
            verdict["reason"].as_str().unwrap_or("")
        ),
        Some(other) => other.to_owned(),
        None => verdict.to_string(),
    }
}

/// The two streams side by side, one line a call where the answers are equal and two where they part.
fn listing(streams: &[Vec<Value>; 2]) -> String {
    let mut text = String::new();
    let calls = streams[0].len().max(streams[1].len());
    for at in 0..calls {
        let (one, other) = (streams[0].get(at), streams[1].get(at));
        let request = one
            .or(other)
            .map(|event| format!("{} {}", event["op"], event["request"]));
        text.push_str(&format!("[{at}] {}\n", request.unwrap_or_default()));
        let answer = |event: Option<&Value>| match event {
            Some(event) => event["answer"].to_string(),
            None => "(no call: the run had stopped)".to_owned(),
        };
        if one.map(|event| &event["answer"]) == other.map(|event| &event["answer"]) {
            text.push_str(&format!("      both: {}\n", answer(one)));
        } else {
            text.push_str(&format!(
                "  scripted: {}\n      real: {}\n",
                answer(one),
                answer(other)
            ));
        }
    }
    text
}

fn report_of(parted: &Parted, verdicts: &[Value; 2], streams: &[Vec<Value>; 2]) -> String {
    format!(
        "signature: {}\nparted at call {} ({}), place {:?}\n  scripted: {}\n      real: {}\nverdict on the scripted provider: {}\nverdict on the real build: {}\n\n{}",
        parted.signature,
        parted.event,
        parted.op,
        parted.path,
        parted.scripted,
        parted.real,
        short(&verdicts[0]),
        short(&verdicts[1]),
        listing(streams)
    )
}

fn given_case() -> Value {
    let path = std::env::var_os("H289_CASE").expect("H289_CASE names a case file");
    let text = std::fs::read_to_string(path).expect("the case file reads");
    serde_json::from_str(&text).expect("the case file is JSON")
}

fn run_seeds(out: &Path) {
    let seeds = std::env::var("H289_SEEDS").expect("H289_SEEDS names the seeds, as a..b");
    let (from, to) = seeds.split_once("..").expect("H289_SEEDS is a..b");
    let (from, to): (u64, u64) = (from.parse().expect("a seed"), to.parse().expect("a seed"));
    for directory in ["cases", "parted"] {
        std::fs::create_dir_all(out.join(directory)).expect("a directory of the records");
    }
    let mut lane = Lane::new(out, &format!("s{from}"));
    let mut summary = (std::fs::OpenOptions::new().append(true).create(true))
        .open(out.join(format!("summary-{from}.tsv")))
        .expect("the summary");
    let mut calls = (std::fs::OpenOptions::new().append(true).create(true))
        .open(out.join(format!("calls-{from}.tsv")))
        .expect("the calls");
    for seed in from..to {
        let case = generate(seed);
        let text = serde_json::to_string_pretty(&case).expect("a case encodes");
        std::fs::write(out.join(format!("cases/seed-{seed}.json")), text).expect("the case file");
        let steps = case["steps"].as_array().map_or(0, Vec::len);
        let began = Instant::now();
        let played = lane.play(&case);
        if let Played::Ran { streams, .. } = &played {
            // What the real build answered to each call: the word of the answer, and for a Find its count of results
            // and the words of its reports, by which a reader sees what the generated cases reached.
            for (event, call) in streams[1].iter().enumerate() {
                let answer = &call["answer"];
                let results = answer["results"].as_array().map_or(0, Vec::len);
                let reports: Vec<&str> = (answer["sources"].as_array().into_iter().flatten())
                    .filter_map(|report| report["outcome"].as_str())
                    .collect();
                let version = call["request"]["bind"]["versions"].to_string();
                // Of a Find's results: those of a mapped alias, those of a principal's own record, and those of the host's.
                let of = |held: &dyn Fn(&Value) -> bool| {
                    (answer["results"].as_array().into_iter().flatten())
                        .filter(|result| held(result))
                        .count()
                };
                let aliased = of(&|result| {
                    result["source"] != "memory" && result["source"] != "host_records"
                });
                let own = of(&|result| result["provenance"]["scope"] == "principal");
                let hosted = of(&|result| result["source"] == "host_records");
                let authored = usize::from(answer["provenance"]["author"].is_string());
                writeln!(
                    calls,
                    "{seed}\t{event}\t{}\t{}\t{results}\t{}\t{version}\t{aliased}\t{own}\t{hosted}\t{authored}",
                    call["op"],
                    word(answer),
                    reports.join(",")
                )
                .expect("a line of the calls");
            }
        }
        let line = match played {
            Played::Refused(reason) => format!("{seed}\t{steps}\trefused\t-\t-\t{reason}\t-\t-"),
            Played::Ran {
                verdicts,
                parted: None,
                ..
            } => {
                let (one, other) = (short(&verdicts[0]), short(&verdicts[1]));
                format!("{seed}\t{steps}\tequal\t-\t-\t-\t{one}\t{other}")
            }
            Played::Ran {
                verdicts,
                streams,
                parted: Some(parted),
            } => {
                let report = report_of(&parted, &verdicts, &streams);
                std::fs::write(out.join(format!("parted/seed-{seed}.txt")), report)
                    .expect("the record");
                let (one, other) = (short(&verdicts[0]), short(&verdicts[1]));
                let Parted {
                    event,
                    op,
                    signature,
                    ..
                } = *parted;
                format!("{seed}\t{steps}\tparted\t{event}\t{op}\t{signature}\t{one}\t{other}")
            }
        };
        let line = line.replace('\n', " ");
        writeln!(summary, "{line}\t{:.1}", began.elapsed().as_secs_f64()).expect("a summary line");
    }
    lane.stop();
}

fn replay(out: &Path) {
    let mut lane = Lane::new(out, "replay");
    match lane.play(&given_case()) {
        Played::Refused(reason) => println!("the loader refuses the case: {reason}"),
        Played::Ran {
            verdicts,
            streams,
            parted: Some(parted),
        } => {
            println!("{}", report_of(&parted, &verdicts, &streams));
        }
        Played::Ran {
            verdicts,
            streams,
            parted: None,
        } => println!(
            "the two providers answer alike\nverdict on the scripted provider: {}\nverdict on the real build: {}\n\n{}",
            short(&verdicts[0]),
            short(&verdicts[1]),
            listing(&streams)
        ),
    }
    lane.stop();
}

/// Removes steps of the given case, the last first, while the case still loads and parts under the same signature.
fn shrink(out: &Path) {
    let mut case = given_case();
    let name = std::env::var("H289_NAME").unwrap_or_else(|_| "case".to_owned());
    let mut lane = Lane::new(out, &format!("k{name}"));
    let signature_of = |lane: &mut Lane, case: &Value| match lane.play(case) {
        Played::Ran {
            parted: Some(parted),
            ..
        } => Some(parted.signature),
        _ => None,
    };
    let wanted = (std::env::var("H289_SIG").ok())
        .or_else(|| signature_of(&mut lane, &case))
        .expect("the case parts");
    let mut steps = case["steps"].as_array().expect("the case's steps").clone();
    let mut trials = 0;
    loop {
        let before = steps.len();
        let mut at = steps.len();
        while at > 0 {
            at -= 1;
            let mut fewer = steps.clone();
            fewer.remove(at);
            let mut trial = case.clone();
            trial["steps"] = json!(fewer);
            trials += 1;
            if signature_of(&mut lane, &trial).as_deref() == Some(wanted.as_str()) {
                steps = fewer;
            }
        }
        if steps.len() == before {
            break;
        }
    }
    case["steps"] = json!(steps);
    std::fs::create_dir_all(out.join("shrunk")).expect("a directory of the records");
    let text = serde_json::to_string_pretty(&case).expect("a case encodes");
    std::fs::write(out.join(format!("shrunk/{name}.json")), text).expect("the shrunk case");
    if let Played::Ran {
        verdicts,
        streams,
        parted: Some(parted),
    } = lane.play(&case)
    {
        let report = format!(
            "{trials} trials\n{}",
            report_of(&parted, &verdicts, &streams)
        );
        std::fs::write(out.join(format!("shrunk/{name}.txt")), report).expect("the record");
    }
    lane.stop();
}

/// The lane's one entry, which does nothing where `H289_OUT` names no directory.
#[test]
fn differential() {
    let Some(out) = std::env::var_os("H289_OUT").map(PathBuf::from) else {
        return;
    };
    match std::env::var("H289_MODE").as_deref().unwrap_or("run") {
        "run" => run_seeds(&out),
        "replay" => replay(&out),
        "shrink" => shrink(&out),
        "joint" => joint(&out),
        "dir" => directory(&out),
        "hand" => by_hand(&out),
        other => panic!("H289_MODE is {other:?}"),
    }
}

fn joint_report(out: &Path, name: &str, provider: &mut dyn Provider, fixtures: &Path) {
    let began = Instant::now();
    let report = portable_conformance::run_dir(provider, fixtures, HOST_REVISION)
        .expect("the case files load");
    let passed = |result: &portable_conformance::CaseResult| {
        *result == portable_conformance::CaseResult::Pass
    };
    let failed: Vec<&String> = (report.cases.iter())
        .filter(|case| matches!(case.result, portable_conformance::CaseResult::Fail { .. }))
        .map(|case| &case.name)
        .collect();
    println!(
        "{name}: contract_version {} | build {} | host_revision {} | {} cases, {} pass, {} fail, {} not served | passed {} | {:.1} s",
        report.contract_version,
        report.build,
        report.host_revision,
        report.cases.len(),
        report
            .cases
            .iter()
            .filter(|case| passed(&case.result))
            .count(),
        failed.len(),
        report.not_served.len(),
        report.passed,
        began.elapsed().as_secs_f64()
    );
    for name in failed {
        println!("  failed: {name}");
    }
    let text = serde_json::to_string_pretty(&report).expect("the report encodes");
    std::fs::write(out.join(format!("joint/{name}.json")), text).expect("the report is written");
}

/// The suite run once on each provider and each fixture directory, as the README's block runs it, with each report kept
/// whole: what a joint result names.
fn joint(out: &Path) {
    std::fs::create_dir_all(out.join("joint")).expect("a directory of the records");
    let (release, version_2) = (
        portable_conformance::fixtures_dir(),
        portable_conformance::fixtures_version_2_dir(),
    );
    joint_report(
        out,
        "scripted-release",
        &mut ScriptedProvider::new(),
        &release,
    );
    let mut scripted = ScriptedProvider::optional_operations().with_write();
    joint_report(out, "scripted-version-2", &mut scripted, &version_2);
    for (name, fixtures) in [("tip-release", &release), ("tip-version-2", &version_2)] {
        let build = Build::new();
        let mut provider = build.provider();
        joint_report(out, name, &mut provider, fixtures);
        provider.stop().expect("the daemon stops");
    }
    // The pinned build of release 1, as the README's block starts it, under a data root of this run's own.
    let scratch = private_dir();
    let data = scratch.path().join("data");
    (std::fs::DirBuilder::new().mode(0o700))
        .create(&data)
        .expect("the data root");
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repository = std::fs::canonicalize(repository).expect("the checkout");
    match BuildProvider::from_release(&repository, &data) {
        Ok(mut provider) => {
            joint_report(out, "pinned-release", &mut provider, &release);
            provider.stop().expect("the daemon stops");
        }
        Err(ProviderError(said)) => println!("pinned-release: no provider: {said}"),
    }
}

/// Every case file of the directory that `H289_CASE` names, in the order of their names, each played on both
/// providers: one line a file, and the whole record of each file that parts beside the records.
fn directory(out: &Path) {
    let given = PathBuf::from(std::env::var_os("H289_CASE").expect("H289_CASE names a directory"));
    let mut files: Vec<PathBuf> = (std::fs::read_dir(&given).expect("the directory reads"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    std::fs::create_dir_all(out.join("parted")).expect("a directory of the records");
    let mut lane = Lane::new(out, "d");
    for file in files {
        let name = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("case")
            .to_owned();
        let text = std::fs::read_to_string(&file).expect("the case file reads");
        let case: Value = serde_json::from_str(&text).expect("the case file is JSON");
        match lane.play(&case) {
            Played::Refused(reason) => println!("{name}\tthe loader refuses it: {reason}"),
            Played::Ran {
                verdicts,
                parted: None,
                ..
            } => {
                println!(
                    "{name}\talike\tscripted: {}\treal: {}",
                    short(&verdicts[0]),
                    short(&verdicts[1])
                );
            }
            Played::Ran {
                verdicts,
                streams,
                parted: Some(parted),
            } => {
                println!(
                    "{name}\tPARTED at call {} ({})\tscripted: {}\treal: {}\n\t\tscripted answered {}\n\t\treal answered {}",
                    parted.event,
                    parted.signature,
                    short(&verdicts[0]),
                    short(&verdicts[1]),
                    streams[0]
                        .get(parted.event)
                        .map_or(Value::Null, |call| call["answer"].clone()),
                    streams[1]
                        .get(parted.event)
                        .map_or(Value::Null, |call| call["answer"].clone()),
                );
                let report = report_of(&parted, &verdicts, &streams);
                std::fs::write(out.join(format!("parted/{name}.txt")), report).expect("the record");
            }
        }
    }
    lane.stop();
}

/// One `eidnara-host gateway` of the real build, started and written to by this test and by no provider: its answer
/// lines as they come, and the end of its output.
struct ByHand {
    child: std::process::Child,
    input: Option<std::process::ChildStdin>,
    lines: std::sync::mpsc::Receiver<String>,
}

impl ByHand {
    fn start(build: &Build) -> Self {
        use std::io::BufRead as _;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_eidnara-host"))
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", build.scratch.path().join("data"))
            .env("XDG_CONFIG_HOME", build.scratch.path().join("config"))
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("the gateway starts");
        let output = std::io::BufReader::new(child.stdout.take().expect("the gateway's output"));
        let (sender, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let input = child.stdin.take();
        Self {
            child,
            input,
            lines,
        }
    }

    /// Writes one request line and says what came back within ten seconds: the answer line, or that the output ended.
    fn ask(&mut self, line: &Value) -> String {
        let written = (self.input.as_mut())
            .map(|input| writeln!(input, "{line}").and_then(|()| input.flush()));
        let answer = match self.lines.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(answer) => answer,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                "(the gateway's output has ended)".to_owned()
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => "(no answer within 10 s)".to_owned(),
        };
        let written = match written {
            Some(Ok(())) => "",
            _ => " [the write to the gateway's input failed]",
        };
        format!("-> {line}\n<- {answer}{written}")
    }

    /// Closes the gateway's input and says how the process ended.
    fn end(mut self) -> String {
        drop(self.input.take());
        let began = Instant::now();
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => return format!("the gateway ended: {status}"),
                Ok(None) if began.elapsed().as_secs() < 15 => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                _ => {
                    // The test ends a gateway that it started itself and that did not end within its wait.
                    let _ = self.child.kill();
                    return "the gateway did not end within 15 s of the end of its input"
                        .to_owned();
                }
            }
        }
    }
}

/// What the gateway itself writes behind the loss of its daemon, with no provider between: two gateways bound while the
/// daemon runs, the daemon stopped as the build provider stops it for a case, and then each gateway asked in its own order.
fn by_hand(_out: &Path) {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the daemon starts");
    let bind = |id: &str, workspace: &str| {
        json!({"bind": {"request_id": id, "versions": [1], "workspace": workspace, "principal": "p",
            "host_session": "s", "sources": ["memory", "host_records"], "operations": ["find", "read"]}})
    };
    let find = |id: &str, handle: &str, query: &str, sources: Value, candidates: bool| {
        let mut find = json!({"request_id": id, "handle": handle, "query": query, "sources": sources,
            "limit": 5, "deadline_ms": 5000});
        if candidates {
            find["candidates"] = json!([{"source": "host_records", "key": "hr-1", "revision": 1, "fields": ["bravo"]}]);
        }
        json!({"find": find})
    };
    let handle = |said: &str| {
        let answer = said
            .lines()
            .last()
            .unwrap_or_default()
            .trim_start_matches("<- ");
        let answer: Value = serde_json::from_str(answer).unwrap_or(Value::Null);
        answer["handle"].as_str().unwrap_or("no-handle").to_owned()
    };
    let (mut first, mut second) = (ByHand::start(&build), ByHand::start(&build));
    let (one, other) = (
        first.ask(&bind("b-1", "h289-by-hand-1")),
        second.ask(&bind("b-2", "h289-by-hand-2")),
    );
    let (one, other) = (handle(&one), handle(&other));
    println!("two gateways are bound; the daemon is stopped now, as `store: unavailable` stops it");
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the daemon stops");
    println!("\nGateway 1: a Find with a term first, then a Find with no term.");
    println!(
        "{}",
        first.ask(&find("f-1", &one, "bravo", json!(["memory"]), false))
    );
    println!(
        "{}",
        first.ask(&find("f-2", &one, "", json!(["memory"]), false))
    );
    println!("{}", first.end());
    println!(
        "\nGateway 2: a Find with no term, one of the host's records alone, one whose candidate names `memory`, then a Find with a term, then the first two again."
    );
    println!(
        "{}",
        second.ask(&find("f-1", &other, "", json!(["memory"]), false))
    );
    println!(
        "{}",
        second.ask(&find("f-2", &other, "bravo", json!(["host_records"]), true))
    );
    let mut wrong = find(
        "f-3",
        &other,
        "bravo",
        json!(["memory", "host_records"]),
        true,
    );
    wrong["find"]["candidates"][0]["source"] = json!("memory");
    println!("{}", second.ask(&wrong));
    println!(
        "{}",
        second.ask(&find("f-4", &other, "bravo", json!(["memory"]), false))
    );
    println!(
        "{}",
        second.ask(&find("f-5", &other, "", json!(["memory"]), false))
    );
    println!(
        "{}",
        second.ask(&find("f-6", &other, "bravo", json!(["host_records"]), true))
    );
    println!("{}", second.end());
    if let Err(ProviderError(said)) = provider.stop() {
        println!("the provider's stop: {said}");
    }
}
