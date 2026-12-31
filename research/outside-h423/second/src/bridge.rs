//! Seat h423 (use, usability; O3.2): the line bridge that the walk needed and that no published program is.
//!
//! The one thing at the tip that serves `host_references` is the conformance crate's scripted provider, a Rust value
//! that takes typed requests. A host is a program that writes lines. This module stands between: it takes one request
//! line as text, decodes it with the contract crate's own decoder (so a line that the contract refuses is refused here
//! by the same rule), hands the typed request to the scripted provider under a gateway's name, and gives the answer back
//! as the line that its `Serialize` writes. Every line and every answer is kept word for word in a transcript.

use portable_conformance::{Provider, ScriptedProvider, Sent, Statement, StoreState};
use portable_contract::{Request, decode_request};
use serde_json::{Map, Value, json};

pub struct Bridge {
    pub provider: ScriptedProvider,
    /// Each exchange: the gateway's name, the line sent and the answer line.
    pub transcript: Vec<(String, String, String)>,
    /// How many request lines were sent, by operation word.
    pub lines: std::collections::BTreeMap<String, u64>,
    /// While set, a line is neither counted nor kept: the observer's own lines, which no host would send.
    pub quiet: bool,
    /// How many Binds were bound: one gateway process each on a real build.
    pub gateways: u64,
}

impl Bridge {
    pub fn new(scan_bound: Option<u32>) -> Self {
        let mut provider = ScriptedProvider::optional_operations().with_write();
        provider.open(scan_bound).expect("the scripted store opens");
        Self {
            provider,
            transcript: Vec::new(),
            lines: Default::default(),
            gateways: 0,
            quiet: false,
        }
    }

    pub fn workspace(&mut self, id: &str) {
        (self.provider.seed(&Statement::workspace(id))).expect("a workspace statement");
    }

    pub fn restart(&mut self) {
        (self.provider.set_store(&StoreState::Restarted)).expect("the store restarts");
    }

    pub fn close(&mut self, gateway: &str) {
        self.provider.close(gateway).expect("the gateway closes");
    }

    /// One line to one gateway, and its answer line.
    pub fn send(&mut self, gateway: &str, line: &str) -> Value {
        let answer = self.answer(gateway, line);
        if !self.quiet {
            (self.transcript).push((gateway.to_owned(), line.to_owned(), answer.clone()));
        }
        serde_json::from_str(&answer).expect("an answer line is JSON")
    }

    /// One line to one gateway, and its answer as the line that a gateway would write.
    pub fn answer(&mut self, gateway: &str, line: &str) -> String {
        let plain = Map::new;
        let request = match decode_request(line.as_bytes()) {
            Ok(request) => request,
            Err(malformed) => {
                if !self.quiet {
                    *self.lines.entry("refused at decode".into()).or_default() += 1;
                }
                let mut answer = Map::new();
                if let Some(id) = malformed.request_id {
                    answer.insert("request_id".into(), id.into());
                }
                answer.insert("refusal".into(), "malformed_request".into());
                return Value::Object(answer).to_string();
            }
        };
        let word = match &request {
            Request::Bind(_) => "bind",
            Request::Find(_) => "find",
            Request::Read(_) => "read",
            Request::Reach(_) => "reach",
            Request::End(_) => "end",
            Request::Write(write) => match write.form {
                portable_contract::WriteForm::Refer(_) => "refer",
                portable_contract::WriteForm::Retire(_) => "retire",
                _ => "write of memory",
            },
            Request::Capture(_) => "capture",
        };
        if !self.quiet {
            *self.lines.entry(word.into()).or_default() += 1;
        }
        let failed = |error: portable_conformance::ProviderError| {
            json!({"provider_error": error.to_string()}).to_string()
        };
        let line_of = |answer: Result<String, portable_conformance::ProviderError>| match answer {
            Ok(line) => line,
            Err(error) => failed(error),
        };
        fn written<T: serde::Serialize>(value: &T) -> String {
            serde_json::to_string(value).expect("an answer encodes")
        }
        match request {
            Request::Bind(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                let answer = self.provider.bind(gateway, &sent);
                if let Ok(answer) = &answer {
                    if !self.quiet && written(answer).contains("\"handle\"") {
                        self.gateways += 1;
                    }
                }
                line_of(answer.map(|answer| written(&answer)))
            }
            Request::Find(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                line_of((self.provider.find(gateway, &sent)).map(|answer| written(&answer)))
            }
            Request::Read(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                line_of((self.provider.read(gateway, &sent)).map(|answer| written(&answer)))
            }
            Request::Reach(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                line_of((self.provider.reach(gateway, &sent)).map(|answer| written(&answer)))
            }
            Request::End(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                line_of((self.provider.end(gateway, &sent)).map(|answer| written(&answer)))
            }
            Request::Write(request) => {
                let sent = Sent {
                    request,
                    extra: plain(),
                };
                line_of((self.provider.write(gateway, &sent)).map(|answer| written(&answer)))
            }
            Request::Capture(_) => json!({"bridge": "this walk sends no capture"}).to_string(),
        }
    }

    /// The transcript as text: `gateway > line` and `gateway < answer`, with each handle cut to `@H@`.
    pub fn transcript_text(&self) -> String {
        let mut text = String::new();
        for (gateway, line, answer) in &self.transcript {
            text.push_str(&format!(
                "{gateway} > {}\n{gateway} < {}\n",
                cut(line),
                cut(answer)
            ));
        }
        text
    }
}

/// Cuts the value of each `handle` member to `@H@`, so that two runs can be compared byte for byte.
pub fn cut(line: &str) -> String {
    let mut text = line.to_owned();
    while let Some(at) = text.find("\"handle\":\"") {
        let from = at + "\"handle\":\"".len();
        let Some(len) = text[from..].find('"') else {
            break;
        };
        if &text[from..from + len] == "@H@" {
            // Already cut: move the marker out of the search's way.
            text.replace_range(at..from, "\"handle\" :\"");
            continue;
        }
        text.replace_range(from..from + len, "@H@");
        text.replace_range(at..from, "\"handle\" :\"");
    }
    text.replace("\"handle\" :\"", "\"handle\":\"")
}
