// A prototype of what the release does not carry: a form that puts a host's program between the suite and a provider
// for version 2 as well. It is the README's `ThroughProgram` in small: the program gets as its gateway command a relay
// of two `cat` over a pair of named pipes, and a thread at their far end decodes each request line with the contract
// crate and hands it to the wrapped provider. Unlike the suite's far end it hands on a version 2 binding and the
// requests `reach`, `end`, `write` and `capture`. It has none of `ThroughProgram`'s guards, variations and bounds on
// waits; it stands in a test of an outside seat and in no gate.
use portable_conformance::{Opened, Provider, ProviderError, Sent, SentCapture, Statement, StoreState, Stored};
use portable_contract::{
    Answer, BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, Request, WriteAnswer, WriteRequest,
    decode_answer, decode_request,
};
use serde::Serialize;
use serde_json::{Map, json};
use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub const RELAY: &str = "cat \"$1\" & exec cat > \"$2\"";

struct Wire {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    far: Option<JoinHandle<()>>,
    dir: PathBuf,
}

pub struct ThroughHost<P> {
    inner: Arc<Mutex<P>>,
    program: Vec<OsString>,
    scratch: PathBuf,
    wires: HashMap<String, Wire>,
    /// The first failure of the wrapped provider that a far end met, which the next answer that is missing reports.
    failure: Arc<Mutex<Option<ProviderError>>>,
    made: u64,
}

fn plain<T>(request: T) -> Sent<T> {
    Sent { request, extra: Map::new() }
}

fn encoded<T: Serialize>(answer: Result<T, ProviderError>) -> Result<Vec<u8>, ProviderError> {
    let mut line = serde_json::to_vec(&answer?).map_err(|e| ProviderError(e.to_string()))?;
    line.push(b'\n');
    Ok(line)
}

fn refused(request_id: Option<String>) -> Result<Vec<u8>, ProviderError> {
    let line = match request_id {
        Some(id) => json!({"request_id": id, "refusal": "malformed_request"}),
        None => json!({"refusal": "malformed_request"}),
    };
    Ok((line.to_string() + "\n").into_bytes())
}

/// The far end of one gateway's relay: each request line goes to the wrapped provider as the contract crate decodes it.
pub fn serve<P: Provider>(
    inner: &Mutex<P>,
    gateway: &str,
    requests: PathBuf,
    answers: PathBuf,
    failure: &Mutex<Option<ProviderError>>,
) {
    let (Ok(requests), Ok(mut answers)) = (
        std::fs::File::open(requests),
        std::fs::OpenOptions::new().write(true).open(answers),
    ) else {
        return;
    };
    for line in BufReader::new(requests).split(b'\n') {
        let Ok(line) = line else { return };
        let mut provider = inner.lock().unwrap();
        let answer = match decode_request(&line) {
            Ok(Request::Bind(r)) => encoded(provider.bind(gateway, &plain(r))),
            Ok(Request::Find(r)) => encoded(provider.find(gateway, &plain(r))),
            Ok(Request::Read(r)) => encoded(provider.read(gateway, &plain(r))),
            Ok(Request::Reach(r)) => encoded(provider.reach(gateway, &plain(r))),
            Ok(Request::End(r)) => encoded(provider.end(gateway, &plain(r))),
            Ok(Request::Write(r)) => encoded(provider.write(gateway, &plain(r))),
            Ok(Request::Capture(r)) => {
                // The contract crate holds the form `offer` alone; each part goes on as the crate serializes it.
                let portable_contract::CaptureForm::Offer(offer) = r.form;
                let part = |part: &portable_contract::Part| match serde_json::to_value(part) {
                    Ok(serde_json::Value::Object(part)) => part,
                    _ => Map::new(),
                };
                let form = portable_conformance::CaptureCallForm::Offer { parts: offer.parts.iter().map(part).collect() };
                let sent = SentCapture { request_id: r.request_id, handle: r.handle, deadline_ms: r.deadline_ms, form };
                encoded(provider.capture(gateway, &sent))
            }
            Err(malformed) => refused(malformed.request_id),
        };
        drop(provider);
        match answer {
            Ok(line) if answers.write_all(&line).is_ok() => {}
            Ok(_) => return,
            Err(cause) => {
                failure.lock().unwrap().get_or_insert(cause);
                return;
            }
        }
    }
}

impl<P: Provider + Send + 'static> ThroughHost<P> {
    pub fn new(inner: P, program: Vec<OsString>, scratch: PathBuf) -> Self {
        Self {
            inner: Arc::new(Mutex::new(inner)),
            program,
            scratch,
            wires: HashMap::new(),
            failure: Arc::new(Mutex::new(None)),
            made: 0,
        }
    }

    /// Ends every program and returns the wrapped provider.
    pub fn into_inner(mut self) -> P {
        self.end_all();
        let Self { inner, .. } = self;
        let inner = Arc::try_unwrap(inner).unwrap_or_else(|_| panic!("a far end still serves"));
        inner.into_inner().unwrap()
    }

    fn failed(&self, what: &str) -> ProviderError {
        match self.failure.lock().unwrap().take() {
            Some(cause) => cause,
            None => ProviderError(format!("the program failed: {what}")),
        }
    }

    /// The program of `gateway`, started at its first call with the relay as its gateway command.
    fn wire(&mut self, gateway: &str) -> Result<&mut Wire, ProviderError> {
        if !self.wires.contains_key(gateway) {
            self.made += 1;
            let dir = self.scratch.join(format!("w{}", self.made));
            let io = |cause: std::io::Error| ProviderError(format!("the form's pipes: {cause}"));
            std::fs::create_dir(&dir).map_err(io)?;
            let (requests, answers) = (dir.join("requests"), dir.join("answers"));
            for pipe in [&requests, &answers] {
                let made = Command::new("mkfifo").arg(pipe).status().map_err(io)?;
                if !made.success() {
                    return Err(ProviderError("mkfifo failed".into()));
                }
            }
            let (inner, failure, name) = (self.inner.clone(), self.failure.clone(), gateway.to_owned());
            let (far_requests, far_answers) = (requests.clone(), answers.clone());
            let far = std::thread::spawn(move || serve(&*inner, &name, far_requests, far_answers, &failure));
            let mut child = Command::new(&self.program[0])
                .args(&self.program[1..])
                .args(["sh", "-c", RELAY, "sh"])
                .args([&answers, &requests])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(io)?;
            let (input, output) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
            self.wires.insert(gateway.to_owned(), Wire { child, input, output, far: Some(far), dir });
        }
        Ok(self.wires.get_mut(gateway).unwrap())
    }

    /// Writes one request line to the gateway's program and reads the one answer line it owes.
    fn ask<A: Answer>(&mut self, gateway: &str, line: Vec<u8>) -> Result<A, ProviderError> {
        let wire = self.wire(gateway)?;
        let wrote = wire.input.as_mut().map(|input| input.write_all(&line).and_then(|()| input.flush()));
        let mut answer = Vec::new();
        let read = wire.output.read_until(b'\n', &mut answer);
        if !matches!(wrote, Some(Ok(()))) || !matches!(read, Ok(n) if n > 0) {
            return Err(self.failed("the host's program gave no answer line"));
        }
        decode_answer::<A>(&answer).ok_or_else(|| {
            ProviderError(format!("the program failed: its answer line does not decode: {}", String::from_utf8_lossy(&answer)))
        })
    }

    fn end_wire(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let Some(mut wire) = self.wires.remove(gateway) else { return Ok(()) };
        drop(wire.input.take()); // the end of its input ends the program, which ends its gateway command
        let status = wire.child.wait().map_err(|cause| ProviderError(cause.to_string()))?;
        if let Some(far) = wire.far.take() {
            let _ = far.join();
        }
        let _ = std::fs::remove_dir_all(&wire.dir);
        match status.code() {
            Some(0) => Ok(()),
            other => Err(ProviderError(format!("the program failed: it ended with {other:?} at the end of its input"))),
        }
    }

    fn end_all(&mut self) {
        let names: Vec<String> = self.wires.keys().cloned().collect();
        for name in names {
            let _ = self.end_wire(&name);
        }
    }
}

impl<P: Provider + Send + 'static> Provider for ThroughHost<P> {
    fn build_identity(&self) -> String {
        self.inner.lock().unwrap().build_identity()
    }
    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.end_all();
        self.failure.lock().unwrap().take();
        self.inner.lock().unwrap().open(scan_bound)
    }
    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.lock().unwrap().seed(statement)
    }
    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.lock().unwrap().set_store(state)
    }
    fn bind(&mut self, gateway: &str, request: &Sent<BindRequest>) -> Result<BindAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn reach(&mut self, gateway: &str, request: &Sent<ReachRequest>) -> Result<ReachAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn end(&mut self, gateway: &str, request: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn write(&mut self, gateway: &str, request: &Sent<WriteRequest>) -> Result<WriteAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn capture(&mut self, gateway: &str, request: &SentCapture) -> Result<CaptureAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn find(&mut self, gateway: &str, request: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn read(&mut self, gateway: &str, request: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        self.ask(gateway, request.line())
    }
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let ended = self.end_wire(gateway);
        let closed = self.inner.lock().unwrap().close(gateway);
        ended.and(closed)
    }
}
