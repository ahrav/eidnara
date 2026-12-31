//! The adapter of the second provider: it implements the conformance crate's `Provider` over the script
//! `provider.ts`, one process a gateway, one JSON object a line, and runs a directory of case files.
//! Written by outside seat h269 from the README and the rustdoc of `portable-conformance` and `portable-contract`;
//! outside seat h444 brought it to the crate's interface of 31 December (the statements `erase` and `delete`, the
//! member `has_repository`) and added the mode `scripted`, which runs a case directory on the crate's own scripted
//! provider.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use portable_conformance::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored, run_dir};
use portable_contract::{
    Answer, BindAnswer, BindRequest, EndAnswer, EndRequest, FindAnswer, FindRequest, ReachAnswer, ReachRequest,
    ReadAnswer, ReadRequest, WriteAnswer, WriteRequest, decode_answer,
};
use serde_json::{Value, json};

struct Gateway {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Vec<u8>>,
}

struct Second {
    script: PathBuf,
    base: PathBuf,
    store: PathBuf,
    cases: u32,
    scan_bound: Option<u32>,
    gateways: HashMap<String, Gateway>,
    identity: String,
}

fn err<E: std::fmt::Display>(e: E) -> ProviderError {
    ProviderError(e.to_string())
}

impl Second {
    fn script(&self, mode: &str, input: &str) -> Result<String, ProviderError> {
        let mut child = Command::new("bun")
            .arg(&self.script)
            .arg(mode)
            .arg(&self.store)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(err)?;
        child.stdin.take().expect("piped").write_all(input.as_bytes()).map_err(err)?;
        let out = child.wait_with_output().map_err(err)?;
        if !out.status.success() {
            let said = String::from_utf8_lossy(&out.stderr);
            let last = said.lines().rev().find(|l| l.contains("rror")).unwrap_or("no word");
            return Err(ProviderError(format!("the script's {mode} failed: {last}")));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn call<T: Answer + serde::Serialize>(&mut self, gateway: &str, line: Vec<u8>) -> Result<T, ProviderError> {
        if !self.gateways.contains_key(gateway) {
            let mut command = Command::new("bun");
            command.arg(&self.script).arg("gateway").arg(&self.store);
            if let Some(bound) = self.scan_bound {
                command.arg("--scan-bound").arg(bound.to_string());
            }
            let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(err)?;
            let stdin = child.stdin.take();
            let mut out = BufReader::new(child.stdout.take().expect("piped"));
            let (send, lines) = channel();
            std::thread::spawn(move || {
                loop {
                    let mut line = Vec::new();
                    match out.read_until(b'\n', &mut line) {
                        Ok(n) if n > 0 => {
                            if send.send(line).is_err() {
                                break;
                            }
                        }
                        _ => break,
                    }
                }
            });
            self.gateways.insert(gateway.to_string(), Gateway { child, stdin, lines });
        }
        let held = self.gateways.get_mut(gateway).expect("started above");
        let stdin = held.stdin.as_mut().ok_or_else(|| ProviderError("the gateway's input is closed".into()))?;
        stdin.write_all(&line).and_then(|()| stdin.flush()).map_err(err)?;
        let answer = held
            .lines
            .recv_timeout(Duration::from_secs(10))
            .map_err(|_| ProviderError("the gateway wrote no answer line within 10 s".into()))?;
        let text = String::from_utf8_lossy(&answer).trim_end().to_string();
        let decoded: T = decode_answer(&answer)
            .ok_or_else(|| ProviderError(format!("the answer line does not decode: {text}")))?;
        // A provider over a process fails the call where the decoded answer does not encode back to the line's value.
        let sent: Value = serde_json::from_slice(&answer).map_err(err)?;
        let back = serde_json::to_value(&decoded).map_err(err)?;
        if sent != back {
            return Err(ProviderError(format!("the decoded answer {back} does not encode back to the line {text}")));
        }
        Ok(decoded)
    }
}

fn statement(s: &Statement) -> Value {
    match s {
        Statement::Workspace { workspace, directory, existing_project, resolves, has_repository } => json!({"workspace": {
            "workspace": workspace, "directory": directory, "existing_project": existing_project, "resolves": resolves,
            "has_repository": has_repository}}),
        Statement::Put { workspace, memory } => json!({"put": {"workspace": workspace, "memory": {
            "category": memory.content.category, "summary": memory.content.summary, "rationale": memory.content.rationale,
            "writer": memory.writer, "lineage": memory.lineage, "author": memory.author, "own": memory.own}}}),
        Statement::Correct { key, revision, summary, rationale } => json!({"correct": {
            "key": key, "revision": revision, "summary": summary, "rationale": rationale}}),
        Statement::Retire { key, revision } => json!({"retire": {"key": key, "revision": revision}}),
        Statement::Erase { key, revision } => json!({"erase": {"key": key, "revision": revision}}),
        Statement::Delete { workspace } => json!({"delete": {"workspace": workspace}}),
        Statement::Caution { key, revision, caution } => json!({"caution": {"key": key, "revision": revision, "caution": caution}}),
        Statement::Hide { key, revision } => json!({"hide": {"key": key, "revision": revision}}),
    }
}

impl Provider for Second {
    fn build_identity(&self) -> String {
        self.identity.clone()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let names: Vec<String> = self.gateways.keys().cloned().collect();
        for name in names {
            self.close(&name)?;
        }
        self.cases += 1;
        self.store = self.base.join(format!("case-{}", self.cases));
        self.scan_bound = scan_bound;
        self.script("open", "")?;
        let root = self.store.join("root");
        std::fs::create_dir_all(&root).map_err(err)?;
        Ok(Opened { root: root.to_string_lossy().into_owned() })
    }

    fn seed(&mut self, st: &Statement) -> Result<Option<Stored>, ProviderError> {
        let said = self.script("seed", &statement(st).to_string())?;
        let stored: Value = serde_json::from_str(said.trim()).map_err(err)?;
        Ok(stored.as_object().map(|pair| Stored {
            key: pair["key"].as_str().unwrap_or_default().to_string(),
            revision: pair["revision"].as_u64().unwrap_or_default(),
        }))
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.script("state", &serde_json::to_string(state).map_err(err)?).map(|_| ())
    }

    fn bind(&mut self, gateway: &str, request: &Sent<BindRequest>) -> Result<BindAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn reach(&mut self, gateway: &str, request: &Sent<ReachRequest>) -> Result<ReachAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn end(&mut self, gateway: &str, request: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn write(&mut self, gateway: &str, request: &Sent<WriteRequest>) -> Result<WriteAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn find(&mut self, gateway: &str, request: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn read(&mut self, gateway: &str, request: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        self.call(gateway, request.line())
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if let Some(mut held) = self.gateways.remove(gateway) {
            drop(held.stdin.take());
            held.child.wait().map_err(err)?;
        }
        Ok(())
    }
}

/// usage: second-provider second <provider.ts> <case directory> <host revision> <scratch directory>
///        second-provider build <launcher> <payload directory> <case directory> <host revision> <data root>
///        second-provider release <checkout> <case directory> <host revision> <data root>
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let report = match args[1].as_str() {
        "second" => {
            let (script, cases, host, base) = (PathBuf::from(&args[2]), PathBuf::from(&args[3]), &args[4], PathBuf::from(&args[5]));
            let sum = Command::new("sha256sum").arg(&script).output().expect("sha256sum runs");
            let sum = String::from_utf8_lossy(&sum.stdout).split_whitespace().next().unwrap_or("unknown").to_string();
            let modes: Vec<String> = ["SECOND_WORDS", "SECOND_EXTRA", "SECOND_MUT"]
                .iter()
                .filter_map(|name| std::env::var(name).ok().map(|value| format!("{name}={value}")))
                .collect();
            let identity = format!("second-provider-h444 provider.ts sha256:{sum} [{}]", modes.join(" "));
            let mut provider = Second { script, base: base.clone(), store: base, cases: 0, scan_bound: None, gateways: HashMap::new(), identity };
            let report = run_dir(&mut provider, &cases, host);
            let names: Vec<String> = provider.gateways.keys().cloned().collect();
            for name in names {
                let _ = provider.close(&name);
            }
            report
        }
        "scripted" => {
            // the crate's own scripted provider, in the mode that its page names for version 2's cases
            let mut provider = portable_conformance::ScriptedProvider::optional_operations().with_write();
            run_dir(&mut provider, &PathBuf::from(&args[2]), &args[3])
        }
        "through" => {
            // the release set a second time, through the contract crate's client in front of the second provider
            let (script, cases, host, base) = (PathBuf::from(&args[2]), PathBuf::from(&args[3]), &args[4], PathBuf::from(&args[5]));
            let make = |base: &PathBuf| Second { script: script.clone(), base: base.clone(), store: base.clone(), cases: 0, scan_bound: None, gateways: HashMap::new(), identity: "second-provider-h444".into() };
            let mut direct = make(&base.join("direct"));
            let at_interface = run_dir(&mut direct, &cases, host).expect("the cases load");
            let mut through = portable_conformance::ThroughClient::new(make(&base.join("through")), portable_contract::Client::new);
            let behind_client = run_dir(&mut through, &cases, host).expect("the cases load");
            for line in portable_conformance::comparison(&at_interface, &behind_client) {
                eprintln!("differs: {line}");
            }
            Ok(behind_client)
        }
        "build" => {
            let launch = portable_conformance::Launch {
                launcher: PathBuf::from(&args[2]),
                start_args: vec!["--payload-dir".into(), (&args[3]).into()],
                env: vec![
                    ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                    ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                    ("XDG_CONFIG_HOME".into(), format!("{}.cfg", &args[6]).into()),
                ],
            };
            let mut provider = portable_conformance::BuildProvider::new(launch, &PathBuf::from(&args[6])).expect("the provider");
            let report = run_dir(&mut provider, &PathBuf::from(&args[4]), &args[5]);
            provider.stop().expect("the daemon stops");
            report
        }
        "release" => {
            let mut provider = portable_conformance::BuildProvider::from_release(&PathBuf::from(&args[2]), &PathBuf::from(&args[5])).expect("the provider");
            let report = run_dir(&mut provider, &PathBuf::from(&args[3]), &args[4]);
            provider.stop().expect("the daemon stops");
            report
        }
        other => panic!("an unknown mode {other}"),
    };
    match report {
        Ok(report) => println!("{}", serde_json::to_string_pretty(&report).expect("a report encodes")),
        Err(refused) => {
            eprintln!("the case directory was refused: {refused:?}");
            std::process::exit(2);
        }
    }
}
