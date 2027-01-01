//! A writer that keeps the client rules of the writing side, for the measurement: the proof that they can be kept
//! under the published cases.
//!
//! `wiretap strict -- <gateway program> [<argument>...]` stands in a gateway's place as a client's program does. It
//! hands a line to its gateway only where a client may write it, and answers every other line itself with the answer
//! that the contract gives a provider for it:
//!
//! - a line that the contract crate's decoding refuses: `malformed_request`, under the id the line yields;
//! - a Find with `candidates` that no capability of the bound answer takes, or ahead of any bound answer:
//!   `malformed_request`;
//! - a `reach`, an `end`, a `write` or a `capture` that its Bind and the bound answer do not allow: `denied`.
//!
//! It keeps nothing of the reading side: each answer of its gateway goes on as it came. So it is no client; it is
//! what a client's writing side does, and the rows of R1 and R4 of its wire read 0.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, ExitCode, Stdio};

use portable_contract::{MAX_LINE_BYTES, Request, decode_request};
use serde_json::{Value, json};

use crate::behind_the_dashes;

/// What the latest Bind asked for and what its bound answer gave.
#[derive(Default)]
struct Binding {
    sources: Vec<String>,
    operations: Vec<String>,
    version: Option<u64>,
    /// Each capability's source, its operations and whether it takes candidates.
    capabilities: Vec<(String, Vec<String>, bool)>,
    unsupported: Vec<String>,
}

impl Binding {
    fn lists(list: &[String], word: &str) -> bool {
        list.iter().any(|one| one == word)
    }

    fn serves(&self, source: &str, word: &str) -> bool {
        (self.capabilities.iter())
            .any(|(name, operations, _)| name == source && Self::lists(operations, word))
    }

    fn takes(&self, source: &str) -> bool {
        (self.capabilities.iter()).any(|(name, _, candidates)| name == source && *candidates)
    }

    /// Takes a bound answer's members; a refused Bind leaves what stood.
    fn bound(&mut self, answer: &Value) {
        if answer.get("refusal").is_some() || self.version.is_some() {
            return;
        }
        let words = |value: Option<&Value>| -> Vec<String> {
            (value.and_then(Value::as_array))
                .map(|list| {
                    (list.iter())
                        .filter_map(|word| word.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        self.version = answer.get("version").and_then(Value::as_u64);
        self.capabilities = (answer.get("capabilities").and_then(Value::as_array))
            .map(|list| {
                (list.iter())
                    .map(|entry| {
                        let source = entry
                            .get("source")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let candidates = entry
                            .get("candidates")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        (
                            source.to_owned(),
                            words(entry.get("operations")),
                            candidates,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.unsupported = (answer.get("unsupported").and_then(Value::as_array))
            .map(|list| {
                (list.iter())
                    .filter_map(|entry| {
                        entry
                            .get("operation")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default();
    }

    /// The answer that this writer gives a request itself, or nothing where a client may write the line.
    fn own_answer(&self, request: &Request) -> Option<Value> {
        let id = request.request_id();
        let version_2 = self.version == Some(2);
        let denied = || Some(json!({"request_id": id, "outcome": "denied"}));
        match request {
            Request::Bind(_) | Request::Read(_) => None,
            Request::Find(find) => {
                let entries = find.candidates.as_ref()?;
                let allowed = find.sources.iter().any(|source| self.takes(source))
                    && entries.iter().all(|entry| self.takes(&entry.source));
                (!allowed).then(|| json!({"request_id": id, "refusal": "malformed_request"}))
            }
            Request::Reach(_) if version_2 && Self::lists(&self.operations, "reach") => None,
            Request::End(_) if version_2 && Self::lists(&self.operations, "end") => None,
            Request::Write(write)
                if version_2
                    && Self::lists(&self.operations, "write")
                    && Self::lists(&self.sources, &write.source)
                    && self.serves(&write.source, "write") =>
            {
                None
            }
            Request::Capture(_)
                if version_2
                    && Self::lists(&self.operations, "capture")
                    && Self::lists(&self.sources, "memory")
                    && self.serves("memory", "capture")
                    && !Self::lists(&self.unsupported, "capture") =>
            {
                None
            }
            Request::Reach(_) | Request::End(_) | Request::Write(_) | Request::Capture(_) => {
                denied()
            }
        }
    }
}

pub fn main(args: &[OsString]) -> ExitCode {
    let (own, command) = behind_the_dashes(args);
    let ([], [program, arguments @ ..]) = (own, command) else {
        eprintln!("usage: wiretap strict -- <gateway program> [<argument>...]");
        return ExitCode::from(2);
    };
    let child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        eprintln!("wiretap strict: the gateway did not start");
        return ExitCode::from(3);
    };
    let (Some(mut to_gateway), Some(from_gateway)) = (child.stdin.take(), child.stdout.take())
    else {
        return ExitCode::from(3);
    };
    let mut from_gateway = BufReader::new(from_gateway);
    let mut binding = Binding::default();
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let mut lost = false;
    loop {
        let mut line = Vec::new();
        match input.by_ref().take(bound).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let cut = line.len() == MAX_LINE_BYTES && !line.ends_with(b"\n");
        if cut && input.skip_until(b'\n').is_err() {
            break;
        }
        let (own, binds) = match decode_request(&line) {
            Err(malformed) => {
                let mut refusal = json!({"refusal": "malformed_request"});
                if let Some(id) = malformed.request_id {
                    refusal["request_id"] = id.into();
                }
                (Some(refusal), false)
            }
            Ok(request) => {
                let own = binding.own_answer(&request);
                if let Request::Bind(bind) = &request
                    && binding.version.is_none()
                {
                    binding.sources.clone_from(&bind.sources);
                    binding.operations.clone_from(&bind.operations);
                }
                (own, matches!(request, Request::Bind(_)))
            }
        };
        let answer = match own {
            Some(own) => serde_json::to_vec(&own).unwrap_or_default(),
            None => {
                if !line.ends_with(b"\n") {
                    line.push(b'\n');
                }
                let mut answer = Vec::new();
                let asked = to_gateway
                    .write_all(&line)
                    .and_then(|()| to_gateway.flush());
                if asked.is_err()
                    || !matches!(from_gateway.read_until(b'\n', &mut answer), Ok(read) if read > 0)
                {
                    lost = true;
                    break;
                }
                if answer.ends_with(b"\n") {
                    answer.pop();
                }
                if binds && let Ok(value) = serde_json::from_slice::<Value>(&answer) {
                    binding.bound(&value);
                }
                answer
            }
        };
        let written = output
            .write_all(&answer)
            .and_then(|()| output.write_all(b"\n"))
            .and_then(|()| output.flush());
        if written.is_err() {
            break;
        }
    }
    drop(to_gateway);
    let status = child.wait().ok().and_then(|status| status.code());
    match (lost, status) {
        (false, Some(0)) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
