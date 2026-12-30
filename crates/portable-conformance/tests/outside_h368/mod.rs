//! Outside seat h368 (explore, fields; the source's statement O4.4): a joint test result taken as a measurement.
//!
//! [`Timed`] stands between the suite and a provider and keeps, for every call, how long the provider took, the
//! deadline the call stated, and the answer with the values a provider chooses anew at each run (handles, keys,
//! work ids, workspace identities, revisions) named by the order of their first sighting, so that two runs of one
//! case set on one provider lie side by side. The naming is the device of the outside seat h358's `Recording`
//! (`crates/portable-conformance/tests/outside_h358/mod.rs` on `eid-outside/eid-1/outside-h358-system`), written
//! anew here with the time of each call beside it. [`measured`] runs a case set through it and writes the report,
//! the answers and the times. A measurement of the seat's own branch, which no gate and no lane runs.

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::time::{Duration, Instant};

use portable_conformance::{
    Case, CaseResult, Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement,
    StoreState, Stored, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    LeasedWork, ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

/// The value of an environment variable that is set and not empty.
pub fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// The members whose text a provider chooses anew at each run.
const CHOSEN: [&str; 5] = ["handle", "key", "work_id", "workspace", "write_id"];

/// One call as the run saw it.
#[derive(Debug, Clone, Serialize)]
pub struct Call {
    pub case: String,
    /// The call's place among the calls of its case, from 0.
    pub n: usize,
    pub call: &'static str,
    pub gateway: String,
    /// The deadline the request stated, for a Find, a Read, a `write` and a `capture`.
    pub deadline_ms: Option<u32>,
    /// How long the provider took from the call to its return, in microseconds.
    pub elapsed_us: u128,
    /// The answer with each chosen value named, or the provider's error.
    pub answer: Value,
}

/// A provider that keeps what the provider inside it answered, and when.
pub struct Timed<P> {
    pub inner: P,
    pub calls: Vec<Call>,
    /// The setup calls (`open`, `seed`, `set_store`, `close`) of each case, by kind, with their time in microseconds.
    pub setup: Vec<(String, &'static str, u128)>,
    opening: VecDeque<String>,
    case: String,
    in_case: usize,
    asked: Option<String>,
    named: HashMap<String, String>,
}

impl<P> Timed<P> {
    /// A recorder for one run of `cases`: the suite opens a store for each case that its check takes, and for no other.
    pub fn new(inner: P, cases: &[Case]) -> Self {
        let opening = cases.iter().filter(|case| case.check().is_ok());
        Self {
            inner,
            calls: Vec::new(),
            setup: Vec::new(),
            opening: opening.map(|case| case.name.clone()).collect(),
            case: String::new(),
            in_case: 0,
            asked: None,
            named: HashMap::new(),
        }
    }

    fn name(&mut self, kind: &str, value: &str) -> String {
        let of_the_kind = format!("{kind}:");
        let shown = (self.named.keys()).filter(|held| held.starts_with(&of_the_kind));
        let next = shown.count();
        (self.named.entry(format!("{kind}:{value}")))
            .or_insert_with(|| format!("{kind}#{next}"))
            .clone()
    }

    /// `value` with each chosen text in the place of its name, and without the request's id, which counts the run's
    /// requests and so moves behind a case that ended early.
    fn stable(&mut self, value: Value) -> Value {
        match value {
            Value::Object(members) => {
                let mut kept = Map::new();
                let of = (members.get("key").and_then(Value::as_str)).map(str::to_owned);
                let of = of.or_else(|| self.asked.clone()).unwrap_or_default();
                for (member, value) in members {
                    if member == "request_id" {
                        continue;
                    }
                    let value = match value {
                        Value::String(text) if CHOSEN.contains(&member.as_str()) => {
                            Value::String(self.name(&member, &text))
                        }
                        Value::Number(revision) if member == "revision" => {
                            Value::String(self.name(&member, &format!("{of}:{revision}")))
                        }
                        other => self.stable(other),
                    };
                    kept.insert(member, value);
                }
                Value::Object(kept)
            }
            Value::Array(entries) => Value::Array(
                entries
                    .into_iter()
                    .map(|entry| self.stable(entry))
                    .collect(),
            ),
            other => other,
        }
    }

    fn keep<T: Serialize>(
        &mut self,
        call: &'static str,
        gateway: &str,
        deadline_ms: Option<u32>,
        began: Instant,
        answer: &Result<T, ProviderError>,
    ) {
        let elapsed_us = began.elapsed().as_micros();
        let answer = match answer {
            Ok(answer) => {
                let value = serde_json::to_value(answer).expect("an answer that serializes");
                self.stable(value)
            }
            Err(ProviderError(cause)) => json!({ "provider_error": cause }),
        };
        self.calls.push(Call {
            case: self.case.clone(),
            n: self.in_case,
            call,
            gateway: gateway.to_owned(),
            deadline_ms,
            elapsed_us,
            answer,
        });
        self.in_case += 1;
    }

    fn timed(&mut self, kind: &'static str, began: Instant) {
        self.setup
            .push((self.case.clone(), kind, began.elapsed().as_micros()));
    }
}

impl<P: Provider> Provider for Timed<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let case = (self.opening.pop_front()).expect("a case that its check takes");
        self.case = case;
        self.in_case = 0;
        self.named.clear();
        let began = Instant::now();
        let opened = self.inner.open(scan_bound);
        self.timed("open", began);
        opened
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let began = Instant::now();
        let stored = self.inner.seed(statement);
        self.timed("seed", began);
        if let Ok(Some(stored)) = &stored {
            // A put names its key here, in the order of the case's statements, which is the same at every run.
            self.name("key", &stored.key);
            self.name("revision", &format!("{}:{}", stored.key, stored.revision));
        }
        stored
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        let began = Instant::now();
        let set = self.inner.set_store(state);
        self.timed("set_store", began);
        set
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let began = Instant::now();
        let answer = self.inner.bind(gateway, request);
        self.keep("bind", gateway, None, began, &answer);
        answer
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let began = Instant::now();
        let answer = self.inner.reach(gateway, request);
        self.keep("reach", gateway, None, began, &answer);
        answer
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let began = Instant::now();
        let answer = self.inner.end(gateway, request);
        self.keep("end", gateway, None, began, &answer);
        answer
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let deadline = Some(request.request.deadline_ms);
        let began = Instant::now();
        let answer = self.inner.write(gateway, request);
        self.keep("write", gateway, deadline, began, &answer);
        answer
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let deadline = Some(request.deadline_ms);
        let began = Instant::now();
        let answer = self.inner.capture(gateway, request);
        self.keep("capture", gateway, deadline, began, &answer);
        answer
    }

    fn infer(&mut self, work: &LeasedWork, quoted: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, quoted)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let deadline = Some(request.request.deadline_ms);
        let began = Instant::now();
        let answer = self.inner.find(gateway, request);
        self.keep("find", gateway, deadline, began, &answer);
        answer
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        // An answer that holds a revision and no key is of the key the Read asked for.
        self.asked = Some(request.request.key.clone());
        let deadline = Some(request.request.deadline_ms);
        let began = Instant::now();
        let answer = self.inner.read(gateway, request);
        self.keep("read", gateway, deadline, began, &answer);
        self.asked = None;
        answer
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let began = Instant::now();
        let closed = self.inner.close(gateway);
        self.timed("close", began);
        closed
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}

/// The cases of the directory that `H368_CASES` names, or of the release's, in the order the suite runs them, each
/// with the name of its file.
pub fn cases_of_the_environment() -> (Vec<String>, Vec<Case>) {
    let dir = var("H368_CASES").map_or_else(portable_conformance::fixtures_dir, Into::into);
    let cases = load_cases(&dir).expect("the case files load");
    let mut files: Vec<String> = (std::fs::read_dir(&dir).expect("the case directory"))
        .map(|entry| entry.expect("an entry").path())
        .map(|path| (path.file_name().expect("a name").to_string_lossy()).into_owned())
        .collect();
    files.sort();
    assert_eq!(files.len(), cases.len(), "one case a file");
    (files, cases)
}

fn sha256_of(lines: &[String]) -> String {
    let mut digest = Sha256::new();
    for line in lines {
        digest.update(line.as_bytes());
        digest.update(b"\n");
    }
    format!("{:x}", digest.finalize())
}

/// Runs `cases` on `provider` through [`Timed`] under `host_revision` and writes, beside the path `out`:
/// `<out>.report.json`, the suite's report as `serde_json::to_string_pretty` writes it; `<out>.answers.jsonl`, one
/// line a call with the answer under its names; `<out>.times.tsv`, one line a call with its deadline and its time;
/// `<out>.verdicts.tsv`, one line a case; and `<out>.line`, the one line that the run also prints, which holds the
/// three names, the counts and two digests: of the verdicts (the case files' names with `pass`, `fail` and the step,
/// or `not_served`) and of the answers (a provider's error counts as an error, whatever its words).
pub fn measured<P: Provider>(
    provider: P,
    files: &[String],
    cases: &[Case],
    host_revision: &str,
    out: &str,
) -> P {
    let began = Instant::now();
    let mut timed = Timed::new(provider, cases);
    let report = run(&mut timed, cases, host_revision);
    let wall = began.elapsed();
    let write = |suffix: &str, text: String| {
        let path = format!("{out}.{suffix}");
        if let Some(parent) = Path::new(&path).parent() {
            std::fs::create_dir_all(parent).expect("the directory of the records");
        }
        std::fs::write(&path, text).expect("a record is written");
    };
    let pretty = serde_json::to_string_pretty(&report).expect("a report that serializes");
    // The member `inconclusive` is the seat's prototype in the suite: a report of the tip holds none, and reads `-`.
    let members = serde_json::to_value(&report).expect("a report that serializes");
    let inconclusive = (members.get("inconclusive").and_then(Value::as_array))
        .map_or("-".to_owned(), |listed| listed.len().to_string());
    // The member `tightest` is the seat's third prototype: the class of the largest share of a deadline, and its step.
    let tightest = members.get("tightest").filter(|held| !held.is_null());
    let tightest = tightest.map_or("-".to_owned(), |held| {
        let used = held["used"].as_str().unwrap_or("-");
        match held["at"]["step"].as_u64() {
            Some(step) => format!("{used}@{step}"),
            None => used.to_owned(),
        }
    });
    write("report.json", pretty + "\n");

    let mut verdicts = Vec::new();
    let (mut pass, mut fail, mut not_served) = (0, 0, 0);
    for (file, case) in files.iter().zip(&report.cases) {
        let verdict = match &case.result {
            CaseResult::Pass => {
                pass += 1;
                "pass".to_owned()
            }
            CaseResult::Fail { step, reason } => {
                fail += 1;
                let step = step.map_or("-".to_owned(), |step| step.to_string());
                format!("fail\t{step}\t{}", reason.replace(['\t', '\n'], " "))
            }
            CaseResult::NotServed { capability } => {
                not_served += 1;
                let needed = serde_json::to_string(capability).expect("a capability");
                format!("not_served\t-\t{needed}")
            }
        };
        verdicts.push(format!("{file}\t{verdict}"));
    }
    // The digest of the verdicts leaves a failure's words out: they can hold a path or a time of the run.
    let bare: Vec<String> = (verdicts.iter())
        .map(|line| line.split('\t').take(3).collect::<Vec<_>>().join("\t"))
        .collect();
    let verdicts_sha256 = sha256_of(&bare);
    write("verdicts.tsv", verdicts.join("\n") + "\n");

    let mut answers = Vec::new();
    let mut plain = Vec::new();
    let mut times = vec!["case\tn\tcall\tgateway\tdeadline_ms\telapsed_us\terror".to_owned()];
    let mut least: Option<(i128, &Call)> = None;
    for call in &timed.calls {
        answers.push(serde_json::to_string(call).expect("a call that serializes"));
        let is_error = call.answer.get("provider_error").is_some();
        let answer = if is_error {
            json!({ "provider_error": true })
        } else {
            call.answer.clone()
        };
        plain.push(
            json!({"case": call.case, "n": call.n, "call": call.call, "gateway": call.gateway, "answer": answer})
                .to_string(),
        );
        let deadline = call.deadline_ms.map_or("-".to_owned(), |ms| ms.to_string());
        times.push(format!(
            "{}\t{}\t{}\t{}\t{deadline}\t{}\t{}",
            call.case
                .chars()
                .take(60)
                .collect::<String>()
                .replace('\t', " "),
            call.n,
            call.call,
            call.gateway,
            call.elapsed_us,
            u8::from(is_error),
        ));
        if let Some(ms) = call.deadline_ms {
            let slack = i128::from(ms) * 1000 - i128::try_from(call.elapsed_us).expect("a time");
            if least.is_none_or(|(held, _)| slack < held) {
                least = Some((slack, call));
            }
        }
    }
    let answers_sha256 = sha256_of(&plain);
    write("answers.jsonl", answers.join("\n") + "\n");
    write("times.tsv", times.join("\n") + "\n");
    let setup: Vec<String> = (timed.setup.iter())
        .map(|(case, kind, us)| {
            let case: String = case.chars().take(60).collect();
            format!("{case}\t{kind}\t{us}")
        })
        .collect();
    write("setup.tsv", setup.join("\n") + "\n");

    let least = least.map_or("least_slack=-".to_owned(), |(slack, call)| {
        format!(
            "least_slack_us={slack} of_deadline_ms={} at={}:{}",
            call.deadline_ms.expect("a deadline"),
            call.call,
            call.case
                .chars()
                .take(40)
                .collect::<String>()
                .replace(' ', "_"),
        )
    });
    let line = format!(
        "h368 contract_version={} bound_versions={:?} build={} host_revision={} passed={} cases={} pass={pass} fail={fail} not_served={not_served} inconclusive={inconclusive} tightest={tightest} calls={} verdicts_sha256={verdicts_sha256} answers_sha256={answers_sha256} wall_ms={} {least}",
        report.contract_version,
        report.bound_versions,
        report.build,
        report.host_revision,
        report.passed,
        report.cases.len(),
        timed.calls.len(),
        wall.as_millis(),
    );
    println!("{line}");
    write("line", line + "\n");
    timed.inner
}
