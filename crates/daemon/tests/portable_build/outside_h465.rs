//! Outside seat h465 (explore, fields): which words of the contract the case files draw from each runner.
//!
//! Chip verification counts functional coverage beside code coverage: a reference model and the device under test are
//! driven by one stimulus, and bins are laid over the specification's vocabulary. Here the scripted provider is the model,
//! a real build the device, and a bin is a word of an answer, by its operation, the version of its binding and the place
//! it stands in. A recording wrapper at the suite's provider interface samples every answer of a run. The tests write
//! their samples into the directory that `H465_OUT` names and do nothing where it is unset.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use portable_conformance::{
    BuildProvider, CaseResult, Opened, Provider, ProviderError, Quotation, ScriptedProvider, Sent,
    SentCapture, Statement, StoreState, Stored, fixtures_dir, fixtures_version_2_dir, load_cases,
    run,
};
use portable_contract::{
    Attribution, BindAnswer, BindBody, BindRequest, CaptureAnswer, CaptureBody, CaptureOutcome,
    Coverage, EndAnswer, EndBody, EndRequest, FindAnswer, FindBody, FindRequest, LeasedWork,
    ReachAnswer, ReachBody, ReachRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest,
    WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::Value;

use super::{Build, private_dir};

/// The word that a value of the contract is on the line, or its debug form where it is never encoded.
fn word<T: serde::Serialize + std::fmt::Debug>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => format!("{value:?}"),
    }
}

/// A source by its class: the contract's and the suite's own names as they stand, and every other name, which is an
/// alias that a `reach` mapped or a name that no provider serves, as `other`.
fn class(source: &str) -> &str {
    match source {
        "memory" | "host_records" | "host_references" | "derived" | "cautioned" => source,
        _ => "other",
    }
}

/// Whether the keys and revisions of a source are the host's own.
fn hosts_own(source: &str) -> bool {
    matches!(class(source), "host_records" | "host_references")
}

/// The scope word of an attribution, with `+author` and `+applies_to` where the answer names one.
fn attribution(attribution: &Attribution) -> String {
    let mut said = word(&attribution.scope);
    if attribution.author.is_some() {
        said.push_str("+author");
    }
    if attribution.applies_to.is_some() {
        said.push_str("+applies_to");
    }
    said
}

/// A provider that hands every call on and counts what each answer said.
struct Recorder<P> {
    inner: P,
    /// The place of the case in the run, from 1: the count of `open` calls.
    case: usize,
    /// The version that each gateway's binding was bound at.
    versions: HashMap<String, u32>,
    /// For each case and bin, the count of answers that hit it. A bin is `operation`, `version`, `place`, `word`.
    hits: BTreeMap<(usize, [String; 4]), u32>,
    /// The names that stand for what the contract leaves to a provider, each a letter and the count of its kind in the
    /// case so far: `H` for a handle, `K` for a key, `W` for a work id.
    names: HashMap<String, String>,
    /// The names of each key's revisions, in the order of their first sighting in the case.
    revisions: HashMap<(String, u64), String>,
    /// Each answer in its order, with its case: the operation, the gateway and the answer with those names in place.
    answers: Vec<(usize, String)>,
}

impl<P> Recorder<P> {
    fn new(inner: P) -> Self {
        Self {
            inner,
            case: 0,
            versions: HashMap::new(),
            hits: BTreeMap::new(),
            names: HashMap::new(),
            revisions: HashMap::new(),
            answers: Vec::new(),
        }
    }

    /// The name of a value that a provider chose.
    fn name(&mut self, kind: char, value: &str) -> String {
        let known = self.names.keys().filter(|name| name.starts_with(kind));
        let next = format!("{kind}{}", known.count() + 1);
        let named = self.names.entry(format!("{kind}{value}")).or_insert(next);
        named.clone()
    }

    /// The name of a revision of a key.
    fn revision(&mut self, key: &str, revision: u64) -> String {
        let known = self.revisions.keys().filter(|(of, _)| of == key);
        let next = format!("r{}", known.count() + 1);
        let named = self.revisions.entry((key.to_owned(), revision));
        named.or_insert(next).clone()
    }

    /// Puts a name in the place of each handle, key, revision and work id of an answer, and takes out its request id and
    /// what a Bind lists, which two providers may list differently. `asked` is the key that the request named. A key and
    /// a revision of the host's own, of `host_records` or `host_references`, stand as they are: the host chose them, so two
    /// providers answer the same ones; `hosts` says so where the answer names no source itself.
    fn named(&mut self, value: &mut Value, asked: Option<&str>, hosts: bool) {
        match value {
            Value::Array(entries) => {
                for entry in entries {
                    self.named(entry, asked, hosts);
                }
            }
            Value::Object(members) => {
                for dropped in ["request_id", "capabilities", "unsupported"] {
                    members.remove(dropped);
                }
                let source = members.get("source").and_then(Value::as_str);
                let hosts = source.map_or(hosts, hosts_own);
                let key = members.get("key").and_then(Value::as_str);
                let of = key.or(asked).map(str::to_owned);
                let revision = members.get("revision").and_then(Value::as_u64);
                if let (false, Some(of), Some(revision)) = (hosts, of, revision) {
                    let named = self.revision(&of, revision);
                    members.insert("revision".to_owned(), Value::String(named));
                }
                for (member, kind) in [("key", 'K'), ("handle", 'H'), ("work_id", 'W')] {
                    if let (false, Some(Value::String(chosen))) =
                        (hosts && member == "key", members.get(member))
                    {
                        let named = self.name(kind, &chosen.clone());
                        members.insert(member.to_owned(), Value::String(named));
                    }
                }
                for (_, member) in members.iter_mut() {
                    self.named(member, asked, hosts);
                }
            }
            _ => {}
        }
    }

    /// Keeps an answer of the case, in its order. `source` is the source that the request named, where it named one.
    fn keep<T: serde::Serialize>(
        &mut self,
        operation: &str,
        gateway: &str,
        asked: Option<(&str, &str)>,
        answer: &Result<T, ProviderError>,
    ) {
        let mut value = match answer {
            Ok(answer) => serde_json::to_value(answer).unwrap_or(Value::Null),
            Err(_) => Value::String("provider_error".to_owned()),
        };
        let hosts = asked.is_some_and(|(source, _)| hosts_own(source));
        self.named(&mut value, asked.map(|(_, key)| key), hosts);
        let line = format!("{operation}\t{gateway}\t{value}");
        self.answers.push((self.case, line));
    }

    fn hit(&mut self, operation: &str, gateway: &str, place: &str, word: &str) {
        let version = self.versions.get(gateway);
        let version = version.map_or_else(|| "-".to_owned(), u32::to_string);
        let bin = [
            operation.to_owned(),
            version,
            place.to_owned(),
            word.to_owned(),
        ];
        *self.hits.entry((self.case, bin)).or_default() += 1;
    }
}

impl<P: Provider> Provider for Recorder<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.case += 1;
        self.versions.clear();
        self.names.clear();
        self.revisions.clear();
        let bound = if scan_bound.is_some() {
            "stated"
        } else {
            "own"
        };
        self.hit("open", "", "scan_bound", bound);
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let said = match statement {
            Statement::Workspace { .. } => "workspace",
            Statement::Put { .. } => "put",
            Statement::Correct { .. } => "correct",
            Statement::Retire { .. } => "retire",
            Statement::Erase { .. } => "erase",
            Statement::Delete { .. } => "delete",
            Statement::Caution { .. } => "caution",
            Statement::Hide { .. } => "hide",
        };
        let stored = self.inner.seed(statement);
        let place = if stored.is_ok() {
            "statement"
        } else {
            "statement-failed"
        };
        self.hit("seed", "", place, said);
        let pair = match &stored {
            Ok(Some(stored)) => {
                let key = self.name('K', &stored.key);
                format!("{key} {}", self.revision(&stored.key, stored.revision))
            }
            Ok(None) => "none".to_owned(),
            Err(_) => "provider_error".to_owned(),
        };
        self.answers
            .push((self.case, format!("seed\t-\t{said} {pair}")));
        stored
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        let said = match state {
            StoreState::Unavailable => "unavailable".to_owned(),
            StoreState::Restarted => "restarted".to_owned(),
            StoreState::Behind { source } => format!("behind:{}", class(source)),
        };
        let set = self.inner.set_store(state);
        let place = if set.is_ok() { "state" } else { "state-failed" };
        self.hit("store", "", place, &said);
        self.answers
            .push((self.case, format!("store\t-\t{place} {said}")));
        set
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, request);
        self.keep("bind", gateway, None, &answer);
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("bind", gateway, "-", "provider_error"),
            Ok(BindBody::Refused { refusal, versions }) => {
                self.hit("bind", gateway, "refusal", &word(refusal));
                if versions.is_some() {
                    self.hit("bind", gateway, "refusal", "versions_listed");
                }
            }
            Ok(BindBody::Bound {
                version,
                capabilities,
                unsupported,
                ..
            }) => {
                self.versions.insert(gateway.to_owned(), *version);
                self.hit("bind", gateway, "outcome", "bound");
                for capability in capabilities {
                    let source = class(&capability.source);
                    for operation in &capability.operations {
                        let place = format!("capability:{source}");
                        self.hit("bind", gateway, &place, &word(operation));
                    }
                    if capability.candidates {
                        let place = format!("capability:{source}");
                        self.hit("bind", gateway, &place, "candidates");
                    }
                    if let Some(retention) = &capability.retention {
                        let place = format!("retention:{source}");
                        self.hit("bind", gateway, &place, &word(retention));
                    }
                }
                for entry in unsupported {
                    let place = format!("unsupported:{}", word(&entry.operation));
                    self.hit("bind", gateway, &place, &word(&entry.reason));
                }
            }
        }
        answer
    }
    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let answer = self.inner.reach(gateway, request);
        self.keep("reach", gateway, None, &answer);
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("reach", gateway, "-", "provider_error"),
            Ok(ReachBody::Refused { refusal }) => {
                self.hit("reach", gateway, "refusal", &word(refusal));
            }
            Ok(ReachBody::Answered { outcome }) => {
                self.hit("reach", gateway, "outcome", &word(outcome));
            }
        }
        answer
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let answer = self.inner.end(gateway, request);
        self.keep("end", gateway, None, &answer);
        let of = if request.request.source.is_some() {
            "source"
        } else {
            "binding"
        };
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("end", gateway, "-", "provider_error"),
            Ok(EndBody::Refused { refusal }) => {
                self.hit("end", gateway, "refusal", &word(refusal));
            }
            Ok(EndBody::Answered { outcome }) => {
                self.hit("end", gateway, &format!("outcome:{of}"), &word(outcome));
            }
        }
        answer
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let answer = self.inner.write(gateway, request);
        self.keep(
            "write",
            gateway,
            Some((request.request.source.as_str(), "")),
            &answer,
        );
        let form = match &request.request.form {
            WriteForm::Put(_) => "put",
            WriteForm::Correct(_) => "correct",
            WriteForm::Retire(_) => "retire",
            WriteForm::Refer(_) => "refer",
        };
        let of = format!("{}:{form}", class(&request.request.source));
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("write", gateway, "-", "provider_error"),
            Ok(WriteBody::Refused { refusal }) => {
                self.hit("write", gateway, &format!("refusal:{of}"), &word(refusal));
            }
            Ok(WriteBody::Answered(outcome)) => {
                let said = match outcome {
                    WriteOutcome::Written { .. } => "written",
                    WriteOutcome::Changed { .. } => "changed",
                    WriteOutcome::Missing => "missing",
                    WriteOutcome::Denied => "denied",
                    WriteOutcome::Unavailable => "unavailable",
                    _ => "unknown",
                };
                self.hit("write", gateway, &format!("outcome:{of}"), said);
            }
        }
        answer
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let answer = self.inner.capture(gateway, request);
        self.keep("capture", gateway, None, &answer);
        let form = request.form.keys().next().map_or("none", String::as_str);
        let form = match form {
            "offer" | "work" | "result" => form,
            _ => "other",
        };
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("capture", gateway, "-", "provider_error"),
            Ok(CaptureBody::Refused { refusal }) => {
                self.hit(
                    "capture",
                    gateway,
                    &format!("refusal:{form}"),
                    &word(refusal),
                );
            }
            Ok(CaptureBody::Answered(outcome)) => {
                let said = match outcome {
                    CaptureOutcome::Accepted => "accepted",
                    CaptureOutcome::Idle => "idle",
                    CaptureOutcome::Work(_) => "work",
                    CaptureOutcome::Taken => "taken",
                    CaptureOutcome::Expired => "expired",
                    CaptureOutcome::Denied => "denied",
                    CaptureOutcome::Unavailable => "unavailable",
                    _ => "unknown",
                };
                self.hit("capture", gateway, &format!("outcome:{form}"), said);
            }
        }
        answer
    }
    fn infer(&mut self, work: &LeasedWork, said: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, said)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let answer = self.inner.find(gateway, request);
        self.keep("find", gateway, None, &answer);
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("find", gateway, "-", "provider_error"),
            Ok(FindBody::Refused { refusal }) => {
                self.hit("find", gateway, "refusal", &word(refusal));
            }
            Ok(FindBody::Found { results, sources }) => {
                for report in sources {
                    let said = match report.coverage {
                        Coverage::Complete { freshness } => {
                            format!("complete/{}", word(&freshness))
                        }
                        Coverage::Partial { gap, freshness } => {
                            format!("partial/{}/{}", word(&gap), word(&freshness))
                        }
                        Coverage::Denied => "denied".to_owned(),
                        Coverage::Unavailable => "unavailable".to_owned(),
                        _ => "unknown".to_owned(),
                    };
                    let place = format!("source:{}", class(&report.source));
                    self.hit("find", gateway, &place, &said);
                }
                for result in results {
                    let source = class(&result.source);
                    let label = result.label.as_ref().map_or("none".to_owned(), word);
                    self.hit("find", gateway, &format!("result-label:{source}"), &label);
                    let named = result.provenance.as_ref();
                    let named = named.map_or("none".to_owned(), attribution);
                    let place = format!("result-provenance:{source}");
                    self.hit("find", gateway, &place, &named);
                }
                let some = if results.is_empty() { "none" } else { "some" };
                self.hit("find", gateway, "results", some);
            }
        }
        answer
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let answer = self.inner.read(gateway, request);
        let asked = (
            request.request.source.as_str(),
            request.request.key.as_str(),
        );
        self.keep("read", gateway, Some(asked), &answer);
        let place = format!("outcome:{}", class(&request.request.source));
        match answer.as_ref().map(|answer| &answer.body) {
            Err(_) => self.hit("read", gateway, "-", "provider_error"),
            Ok(ReadBody::Refused { refusal }) => {
                self.hit("read", gateway, "refusal", &word(refusal));
            }
            Ok(ReadBody::Answered(ReadOutcome::Content { provenance, .. })) => {
                self.hit("read", gateway, &place, "content");
                let label = provenance.label.as_ref().map_or("none".to_owned(), word);
                self.hit("read", gateway, "content-label", &label);
                let named = attribution(&provenance.attribution());
                self.hit("read", gateway, "content-provenance", &named);
                self.hit(
                    "read",
                    gateway,
                    "content-source-kind",
                    &provenance.source_kind,
                );
            }
            Ok(ReadBody::Answered(outcome)) => {
                let said = match outcome {
                    ReadOutcome::Changed { .. } => "changed",
                    ReadOutcome::Missing => "missing",
                    ReadOutcome::Denied => "denied",
                    ReadOutcome::Unavailable => "unavailable",
                    _ => "unknown",
                };
                self.hit("read", gateway, &place, said);
            }
        }
        answer
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let closed = self.inner.close(gateway);
        self.versions.remove(gateway);
        closed
    }

    fn bind_wait(&self) -> std::time::Duration {
        self.inner.bind_wait()
    }
}

/// The directory that `H465_OUT` names, where it names one.
fn out() -> Option<PathBuf> {
    std::env::var_os("H465_OUT").map(PathBuf::from)
}

/// Runs the case files of `dir` on `provider` behind a recorder, and writes one line for each case and bin that an
/// answer of the case hit, and the run's report beside them. The loader reads the files in the order of their names.
fn record<P: Provider>(out: &Path, runner: &str, set: &str, dir: &Path, provider: P) -> P {
    let cases = load_cases(dir).expect("the cases load");
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(files.len(), cases.len());
    let mut recorder = Recorder::new(provider);
    let report = run(&mut recorder, &cases, "outside-h465");
    assert_eq!(recorder.case, cases.len(), "each case opens one store");
    let mut text = String::new();
    for ((case, [operation, version, place, word]), count) in &recorder.hits {
        let result = match &report.cases[case - 1].result {
            CaseResult::Pass => "pass",
            CaseResult::Fail { .. } => "fail",
            CaseResult::NotServed { .. } => "not_served",
        };
        let file = &files[case - 1];
        writeln!(
            text,
            "{runner}\t{set}\t{case}\t{file}\t{result}\t{operation}\t{version}\t{place}\t{word}\t{count}"
        )
        .expect("a line");
    }
    let samples = out.join(format!("{runner}.{set}.tsv"));
    std::fs::write(samples, text).expect("the samples are written");
    let mut text = String::new();
    for (case, line) in &recorder.answers {
        let result = match &report.cases[case - 1].result {
            CaseResult::Pass => "pass",
            CaseResult::Fail { .. } => "fail",
            CaseResult::NotServed { .. } => "not_served",
        };
        let file = &files[case - 1];
        writeln!(text, "{set}\t{file}\t{result}\t{line}").expect("a line");
    }
    let answers = out.join(format!("{runner}.{set}.answers.tsv"));
    std::fs::write(answers, text).expect("the answers are written");
    let text = serde_json::to_string_pretty(&report).expect("the report encodes");
    let written = out.join(format!("{runner}.{set}.report.json"));
    std::fs::write(written, text).expect("the report is written");
    recorder.inner
}

#[test]
fn outside_h465_the_words_that_the_case_files_draw_from_the_scripted_provider() {
    let Some(out) = out() else { return };
    record(
        &out,
        "scripted",
        "v1",
        &fixtures_dir(),
        ScriptedProvider::new(),
    );
    // The model of a build that binds both versions, as the tip's does: what a refused Bind lists differs.
    let both = ScriptedProvider::both_versions();
    record(&out, "scripted-both", "v1", &fixtures_dir(), both);
    let listing = ScriptedProvider::optional_operations().with_write();
    record(&out, "scripted", "v2", &fixtures_version_2_dir(), listing);
}

#[test]
fn outside_h465_the_words_that_the_case_files_draw_from_a_real_build() {
    let Some(out) = out() else { return };
    for (set, dir) in [("v1", fixtures_dir()), ("v2", fixtures_version_2_dir())] {
        let build = Build::new();
        let mut provider = record(&out, "tip", set, &dir, build.provider());
        provider
            .stop()
            .expect("the last case's gateways close and the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
    }
}

#[test]
fn outside_h465_the_words_that_the_case_files_draw_from_the_pinned_build() {
    let Some(out) = out() else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::fs::canonicalize(root).expect("the repository's root");
    let scratch = private_dir();
    let data = scratch.path().join("data");
    let mut made = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut made, 0o700);
    made.create(&data).expect("the data root");
    let provider = BuildProvider::from_release(&root, &data).expect("the pinned build");
    let mut provider = record(&out, "pinned", "v1", &fixtures_dir(), provider);
    provider.stop().expect("the daemon stops");
}

/// Why the runner of the generated lane does not take the case as it stands but for a valid deadline, or `None` where it
/// takes it: the rule of `shared_cases::carried`, with the first step that it names.
fn not_carried(case: &portable_conformance::Case) -> Option<String> {
    use portable_conformance::Step;
    let valid = |deadline_ms| {
        (portable_contract::DEADLINE_MS.0..=portable_contract::DEADLINE_MS.1).contains(&deadline_ms)
    };
    let fault = |step: &Step| match step {
        Step::Bind(bind) if !bind.extra.is_empty() => Some("a Bind with an undefined member"),
        Step::Find(find) if !find.extra.is_empty() => Some("a Find with an undefined member"),
        Step::Find(find) if !valid(find.deadline_ms) => Some("a Find's deadline out of range"),
        Step::Read(read) if !read.extra.is_empty() => Some("a Read with an undefined member"),
        Step::Read(read) if !valid(read.deadline_ms) => Some("a Read's deadline out of range"),
        Step::Caution(_) => Some("a caution"),
        Step::Hide(_) => Some("a hide"),
        Step::Reach(_) => Some("a reach"),
        Step::End(_) => Some("an end"),
        Step::Erase(_) => Some("an erase"),
        Step::Delete(_) => Some("a delete"),
        Step::Write(_) => Some("a write"),
        Step::Capture(_) => Some("a capture"),
        Step::Store(StoreState::Behind { .. }) => Some("a source put behind"),
        _ => None,
    };
    let found = case.steps.iter().enumerate();
    let mut found = found.filter_map(|(at, step)| fault(step).map(|fault| (at, fault)));
    found
        .next()
        .map(|(at, fault)| format!("step {at} is {fault}"))
}

/// Holds the scripted provider and a real build to each other, answer by answer, over every case file that the runner
/// of the generated lane takes, as the test of the shared cases does over seven, and writes one line for each file: the
/// set, the file, and `alike`, the first difference, or why the file was not run.
#[test]
fn outside_h465_every_case_file_that_the_lane_takes_answer_by_answer_on_both_runners() {
    use super::sequences;
    let Some(out) = out() else { return };
    let build = Build::new();
    let mut real = build.provider();
    let mut text = String::new();
    let mut seed = 0;
    for (set, dir) in [("v1", fixtures_dir()), ("v2", fixtures_version_2_dir())] {
        let cases = load_cases(&dir).expect("the cases load");
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .expect("the directory lists")
            .map(|entry| entry.expect("an entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        files.sort();
        assert_eq!(files.len(), cases.len());
        for (file, mut case) in files.into_iter().zip(cases) {
            seed += 1;
            if let Some(why) = not_carried(&case) {
                writeln!(text, "{set}\t{file}\tnot carried\t{why}").expect("a line");
                continue;
            }
            for step in &mut case.steps {
                match step {
                    portable_conformance::Step::Find(find) => {
                        find.deadline_ms = portable_contract::DEADLINE_MS.1;
                    }
                    portable_conformance::Step::Read(read) => {
                        read.deadline_ms = portable_contract::DEADLINE_MS.1;
                    }
                    _ => {}
                }
            }
            let sequence = sequences::Sequence {
                scan_bound: case.scan_bound,
                steps: case.steps,
                unmasked: sequences::Unmasked::default(),
            };
            let mut scripted = ScriptedProvider::both_versions();
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sequences::run(seed, &sequence, &mut scripted, &mut real)
                    .map(|(agreed, _)| agreed.len())
            }));
            let said = match ran {
                Ok(Ok(steps)) => format!("alike\t{steps} steps"),
                Ok(Err(difference)) => {
                    let whole = out.join(format!("difference.{set}.{file}.txt"));
                    std::fs::write(whole, difference.to_string())
                        .expect("the difference is written");
                    let step = difference
                        .step
                        .map_or("the open".to_owned(), |at| format!("step {at}"));
                    format!("differs\t{step}, in {}", difference.what)
                }
                Err(panic) => {
                    let said = panic.downcast_ref::<String>().map(String::as_str);
                    let said = said.or_else(|| panic.downcast_ref::<&str>().copied());
                    format!("refused by the lane\t{}", said.unwrap_or("a panic"))
                }
            };
            writeln!(text, "{set}\t{file}\t{said}").expect("a line");
        }
    }
    std::fs::write(out.join("answer-by-answer.tsv"), text).expect("the lines are written");
    real.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

/// One planted fault of a provider's answers: a change of one member, made in every answer that holds the member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    FindLabelDropped,
    FindResultsReversed,
    FindLastResultDropped,
    FindCurrentSaidStale,
    FindCompleteSaidPartial,
    FindUnavailableSaidDenied,
    FindAuthorDropped,
    ReadSourceKindAnother,
    ReadLineageAnother,
    ReadLabelDropped,
    /// A fault of one situation, outside `FAULTS`: the label is left out of a Read through an alias that a `reach` mapped.
    ReadOfAnAliasLabelDropped,
    ReadCategoryAnother,
    ReadRationaleLonger,
    ReadAuthorDropped,
    ReadMissingSaidDenied,
    ReadUnavailableSaidMissing,
    ReadChangedNamesTheNextRevision,
    BindListsAFurtherVersion,
    BindNamesAnotherPrincipal,
}

const FAULTS: [Fault; 18] = [
    Fault::FindLabelDropped,
    Fault::FindResultsReversed,
    Fault::FindLastResultDropped,
    Fault::FindCurrentSaidStale,
    Fault::FindCompleteSaidPartial,
    Fault::FindUnavailableSaidDenied,
    Fault::FindAuthorDropped,
    Fault::ReadSourceKindAnother,
    Fault::ReadLineageAnother,
    Fault::ReadLabelDropped,
    Fault::ReadCategoryAnother,
    Fault::ReadRationaleLonger,
    Fault::ReadAuthorDropped,
    Fault::ReadMissingSaidDenied,
    Fault::ReadUnavailableSaidMissing,
    Fault::ReadChangedNamesTheNextRevision,
    Fault::BindListsAFurtherVersion,
    Fault::BindNamesAnotherPrincipal,
];

/// A provider with one planted fault, which counts for each case the answers that the fault changed.
struct Planted<P> {
    inner: P,
    fault: Fault,
    /// For each case of the run, in its order, the count of answers that the fault changed.
    changed: Vec<u32>,
    /// The situation that a fault of a Find or of a Read is confined to, where it is confined: the version of the
    /// binding and the class of the source, each where one is stated.
    only: Option<(Option<u32>, Option<&'static str>)>,
    /// The version that each gateway's binding was bound at.
    versions: HashMap<String, u32>,
}

impl<P> Planted<P> {
    fn count(&mut self, changed: bool) {
        if let (true, Some(count)) = (changed, self.changed.last_mut()) {
            *count += 1;
        }
    }

    /// Whether the fault is made in an answer of this gateway that tells of this source.
    fn here(&self, gateway: &str, source: &str) -> bool {
        let Some((version, of)) = self.only else {
            return true;
        };
        version.is_none_or(|version| self.versions.get(gateway) == Some(&version))
            && of.is_none_or(|of| class(source) == of)
    }
}
impl<P: Provider> Provider for Planted<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.changed.push(0);
        self.versions.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut answer = self.inner.bind(gateway, request)?;
        let changed = match (&mut answer.body, self.fault) {
            (
                BindBody::Refused {
                    versions: Some(listed),
                    ..
                },
                Fault::BindListsAFurtherVersion,
            ) => {
                listed.push(9);
                true
            }
            (BindBody::Bound { scope, .. }, Fault::BindNamesAnotherPrincipal) => {
                scope.principal = "another".to_owned();
                true
            }
            _ => false,
        };
        if let BindBody::Bound { version, .. } = &answer.body {
            self.versions.insert(gateway.to_owned(), *version);
        }
        self.count(changed);
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.inner.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.inner.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.inner.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.inner.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, said: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, said)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        use portable_contract::{Freshness, Gap};
        let mut answer = self.inner.find(gateway, request)?;
        let mut changed = false;
        if let FindBody::Found { results, sources } = &mut answer.body {
            match self.fault {
                Fault::FindLabelDropped => {
                    for result in results.iter_mut() {
                        if self.here(gateway, &result.source) {
                            changed |= result.label.take().is_some();
                        }
                    }
                }
                Fault::FindResultsReversed
                    if results.len() > 1
                        && (results.iter()).all(|result| self.here(gateway, &result.source)) =>
                {
                    results.reverse();
                    changed = true;
                }
                Fault::FindLastResultDropped
                    if (results.last()).is_some_and(|last| self.here(gateway, &last.source)) =>
                {
                    changed = results.pop().is_some();
                }
                Fault::FindAuthorDropped => {
                    for result in results.iter_mut() {
                        if self.here(gateway, &result.source) {
                            let named = result.provenance.as_mut();
                            changed |= named.is_some_and(|named| named.author.take().is_some());
                        }
                    }
                }
                _ => {}
            }
            for report in sources.iter_mut() {
                if !self.here(gateway, &report.source) {
                    continue;
                }
                let (said, fault) = (report.coverage, self.fault);
                report.coverage = match (said, fault) {
                    (
                        Coverage::Complete {
                            freshness: Freshness::Current,
                        },
                        Fault::FindCurrentSaidStale,
                    ) => Coverage::Complete {
                        freshness: Freshness::Stale,
                    },
                    (Coverage::Complete { freshness }, Fault::FindCompleteSaidPartial) => {
                        Coverage::Partial {
                            gap: Gap::ScanBound,
                            freshness,
                        }
                    }
                    (Coverage::Unavailable, Fault::FindUnavailableSaidDenied) => Coverage::Denied,
                    (said, _) => said,
                };
                changed |= report.coverage != said;
            }
        }
        self.count(changed);
        Ok(answer)
    }
    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, request)?;
        let fault = self.fault;
        let here = self.here(gateway, &request.request.source);
        let changed = match &mut answer.body {
            _ if !here => false,
            ReadBody::Answered(ReadOutcome::Content {
                content,
                provenance,
                ..
            }) => match fault {
                Fault::ReadSourceKindAnother => {
                    provenance.source_kind.push_str("-another");
                    true
                }
                Fault::ReadLineageAnother => {
                    provenance.lineage.push_str("-another");
                    true
                }
                Fault::ReadLabelDropped => provenance.label.take().is_some(),
                Fault::ReadOfAnAliasLabelDropped if class(&request.request.source) == "other" => {
                    provenance.label.take().is_some()
                }
                Fault::ReadCategoryAnother => {
                    content.category.push_str("-ANOTHER");
                    true
                }
                Fault::ReadRationaleLonger => {
                    content.rationale.push_str(" and more");
                    true
                }
                Fault::ReadAuthorDropped => provenance.author.take().is_some(),
                _ => false,
            },
            ReadBody::Answered(ReadOutcome::Changed { revision, .. })
                if fault == Fault::ReadChangedNamesTheNextRevision =>
            {
                *revision += 1;
                true
            }
            ReadBody::Answered(outcome @ ReadOutcome::Missing)
                if fault == Fault::ReadMissingSaidDenied =>
            {
                *outcome = ReadOutcome::Denied;
                true
            }
            ReadBody::Answered(outcome @ ReadOutcome::Unavailable)
                if fault == Fault::ReadUnavailableSaidMissing =>
            {
                *outcome = ReadOutcome::Missing;
                true
            }
            _ => false,
        };
        self.count(changed);
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.versions.remove(gateway);
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> std::time::Duration {
        self.inner.bind_wait()
    }
}

/// Runs every case file on the scripted provider with each planted fault in turn, and writes one line for each set,
/// fault and file whose answers the fault changed: the case's result under the fault and the count of changed answers.
/// A file that passes with a changed answer holds that member by no expectation and by no rule of the run.
#[test]
fn outside_h465_the_planted_faults_that_a_case_file_passes_on_the_scripted_provider() {
    let Some(out) = out() else { return };
    let mut text = String::new();
    for (set, dir) in [("v1", fixtures_dir()), ("v2", fixtures_version_2_dir())] {
        let cases = load_cases(&dir).expect("the cases load");
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .expect("the directory lists")
            .map(|entry| entry.expect("an entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        files.sort();
        for fault in FAULTS {
            let inner = match set {
                "v1" => ScriptedProvider::both_versions(),
                _ => ScriptedProvider::optional_operations().with_write(),
            };
            let mut planted = Planted {
                inner,
                fault,
                changed: Vec::new(),
                only: None,
                versions: HashMap::new(),
            };
            let report = run(&mut planted, &cases, "outside-h465");
            assert_eq!(
                planted.changed.len(),
                cases.len(),
                "each case opens one store"
            );
            for ((file, case), changed) in files.iter().zip(&report.cases).zip(&planted.changed) {
                let result = match &case.result {
                    CaseResult::Pass => "pass".to_owned(),
                    CaseResult::Fail { step, .. } => format!("fail at {step:?}"),
                    CaseResult::NotServed { .. } => "not_served".to_owned(),
                };
                if *changed > 0 {
                    writeln!(text, "{set}\t{fault:?}\t{file}\t{result}\t{changed}")
                        .expect("a line");
                }
            }
        }
    }
    std::fs::write(out.join("planted.tsv"), text).expect("the lines are written");
}
const DEFINED: [[&str; 3]; 64] = [
    ["bind", "refusal", "unsupported_version"],
    ["bind", "refusal", "malformed_request"],
    ["bind", "refusal", "directory_unresolved"],
    ["bind", "refusal", "reserved_path_present"],
    ["bind", "refusal", "daemon_unreachable"],
    ["bind", "refusal", "already_bound"],
    ["bind", "refusal", "daemon_busy"],
    ["bind", "outcome", "bound"],
    ["bind", "retention", "reference"],
    ["bind", "retention", "transient"],
    ["bind", "retention", "durable"],
    ["bind", "unsupported_reason", "needs_inference"],
    ["find", "refusal", "malformed_request"],
    ["find", "outcome", "complete"],
    ["find", "outcome", "partial"],
    ["find", "outcome", "denied"],
    ["find", "outcome", "unavailable"],
    ["find", "gap", "scan_bound"],
    ["find", "gap", "deadline"],
    ["find", "gap", "read_interrupted"],
    ["find", "freshness", "current"],
    ["find", "freshness", "stale"],
    ["find", "label", "inferred"],
    ["find", "label", "outdated"],
    ["find", "label", "disputed"],
    ["find", "scope", "workspace"],
    ["find", "scope", "principal"],
    ["read", "refusal", "malformed_request"],
    ["read", "outcome", "content"],
    ["read", "outcome", "changed"],
    ["read", "outcome", "missing"],
    ["read", "outcome", "denied"],
    ["read", "outcome", "unavailable"],
    ["read", "label", "inferred"],
    ["read", "label", "outdated"],
    ["read", "label", "disputed"],
    ["read", "scope", "workspace"],
    ["read", "scope", "principal"],
    ["reach", "refusal", "malformed_request"],
    ["reach", "refusal", "directory_unresolved"],
    ["reach", "refusal", "reserved_path_present"],
    ["reach", "refusal", "daemon_unreachable"],
    ["reach", "refusal", "daemon_busy"],
    ["reach", "outcome", "reached"],
    ["reach", "outcome", "denied"],
    ["end", "refusal", "malformed_request"],
    ["end", "outcome", "ended"],
    ["end", "outcome", "denied"],
    ["write", "refusal", "malformed_request"],
    ["write", "refusal", "write_id_reused"],
    ["write", "refusal", "record_protected"],
    ["write", "outcome", "written"],
    ["write", "outcome", "changed"],
    ["write", "outcome", "missing"],
    ["write", "outcome", "denied"],
    ["write", "outcome", "unavailable"],
    ["capture", "refusal", "malformed_request"],
    ["capture", "outcome", "accepted"],
    ["capture", "outcome", "idle"],
    ["capture", "outcome", "work"],
    ["capture", "outcome", "taken"],
    ["capture", "outcome", "expired"],
    ["capture", "outcome", "denied"],
    ["capture", "outcome", "unavailable"],
];

/// The reasons for which a word of the contract is drawn from no real build by a case file.
const NO_WRITE: &str = "the build lists no write";
const NO_CAPTURE: &str = "the build lists no capture";
const NO_REFERENCES: &str = "the build lists no host_references";
const NO_CAUTION: &str = "the build's provider states no caution";
const NO_LAG: &str = "no build reaches stale: it answers from the records themselves";
const NO_STATEMENT: &str = "no statement of a case brings a provider to it";
const NO_FILE: &str = "no case file asks for it";

/// The ledger: each word that the case files do not draw from both runners, with its reason. A word leaves the list in the
/// change that brings a real build to it, and a word that the contract gains enters it or is drawn.
const NOT_JOINT: [([&str; 3], &str); 26] = [
    (["bind", "refusal", "reserved_path_present"], NO_STATEMENT),
    (["bind", "refusal", "daemon_busy"], NO_STATEMENT),
    (["bind", "retention", "reference"], NO_REFERENCES),
    (
        ["bind", "unsupported_reason", "needs_inference"],
        NO_CAPTURE,
    ),
    (["find", "gap", "deadline"], NO_STATEMENT),
    (["find", "gap", "read_interrupted"], NO_STATEMENT),
    (["find", "freshness", "stale"], NO_LAG),
    (["find", "label", "outdated"], NO_CAUTION),
    (["find", "label", "disputed"], NO_CAUTION),
    (["read", "label", "outdated"], NO_CAUTION),
    (["read", "label", "disputed"], NO_CAUTION),
    (["reach", "refusal", "reserved_path_present"], NO_STATEMENT),
    (["reach", "refusal", "daemon_busy"], NO_STATEMENT),
    (["write", "refusal", "malformed_request"], NO_WRITE),
    (["write", "refusal", "write_id_reused"], NO_WRITE),
    (["write", "refusal", "record_protected"], NO_FILE),
    (["write", "outcome", "written"], NO_WRITE),
    (["write", "outcome", "changed"], NO_WRITE),
    (["write", "outcome", "missing"], NO_WRITE),
    (["write", "outcome", "unavailable"], NO_WRITE),
    (["capture", "outcome", "accepted"], NO_CAPTURE),
    (["capture", "outcome", "idle"], NO_CAPTURE),
    (["capture", "outcome", "work"], NO_CAPTURE),
    (["capture", "outcome", "taken"], NO_CAPTURE),
    (["capture", "outcome", "expired"], NO_CAPTURE),
    (["capture", "outcome", "unavailable"], NO_FILE),
];
type Word = [String; 3];

/// The words of the contract that a bin holds, each by its operation and its kind.
fn words(bin: &[String; 4]) -> Vec<Word> {
    let [operation, _, place, word] = bin;
    let (head, _) = place.split_once(':').unwrap_or((place, ""));
    let said = |kind: &str, word: &str| [operation.clone(), kind.to_owned(), word.to_owned()];
    let scope = |word: &str| word.split('+').next().unwrap_or(word).to_owned();
    match (operation.as_str(), head) {
        ("bind", "refusal") if word != "versions_listed" => vec![said("refusal", word)],
        ("bind", "outcome") => vec![said("outcome", word)],
        ("bind", "retention") => vec![said("retention", word)],
        ("bind", "unsupported") => vec![said("unsupported_reason", word)],
        ("find", "source") => match word.split('/').collect::<Vec<_>>().as_slice() {
            ["complete", freshness] => {
                vec![said("outcome", "complete"), said("freshness", freshness)]
            }
            ["partial", gap, freshness] => vec![
                said("outcome", "partial"),
                said("gap", gap),
                said("freshness", freshness),
            ],
            [outcome] => vec![said("outcome", outcome)],
            _ => Vec::new(),
        },
        ("find", "result-label") | ("read", "content-label") if word != "none" => {
            vec![said("label", word)]
        }
        ("find", "result-provenance") if word != "none" => vec![said("scope", &scope(word))],
        ("read", "content-provenance") => vec![said("scope", &scope(word))],
        ("find" | "read" | "reach" | "end" | "write" | "capture", "refusal") => {
            vec![said("refusal", word)]
        }
        ("read" | "reach" | "end" | "write" | "capture", "outcome") => vec![said("outcome", word)],
        _ => Vec::new(),
    }
}

/// What a run behind the recorder showed of each case, in the order of the cases.
struct Shown {
    /// Whether the case passed.
    passed: Vec<bool>,
    /// Whether the case was not served.
    not_served: Vec<bool>,
    /// The words that the run's report lists, each as its operation, its kind and the word.
    listed: std::collections::BTreeSet<String>,
    /// The words that the case's answers held.
    words: Vec<std::collections::BTreeSet<Word>>,
    /// The case's statements, store states and answers in their order, with names in the place of what a provider chose.
    answers: Vec<Vec<String>>,
}

/// Runs the cases on the provider behind a recorder.
fn shown<P: Provider>(provider: P, cases: &[portable_conformance::Case]) -> (Shown, P) {
    let mut recorder = Recorder::new(provider);
    let report = run(&mut recorder, cases, "outside-h465");
    assert_eq!(recorder.case, cases.len(), "each case opens one store");
    let passed = report
        .cases
        .iter()
        .map(|case| case.result == CaseResult::Pass);
    let not_served = |case: &portable_conformance::CaseReport| {
        matches!(case.result, CaseResult::NotServed { .. })
    };
    let mut shown = Shown {
        passed: passed.collect(),
        not_served: report.cases.iter().map(not_served).collect(),
        listed: report.drawn.keys().cloned().collect(),
        words: vec![std::collections::BTreeSet::new(); cases.len()],
        answers: vec![Vec::new(); cases.len()],
    };
    for (case, bin) in recorder.hits.keys() {
        shown.words[case - 1].extend(words(bin));
    }
    for (case, line) in &recorder.answers {
        shown.answers[case - 1].push(line.clone());
    }
    (shown, recorder.inner)
}

/// The first place at which two runs of a case part, with what each kept there.
fn parts(one: &[String], other: &[String]) -> Option<String> {
    let none = String::from("nothing");
    (0..one.len().max(other.len())).find_map(|at| {
        let (one, other) = (one.get(at).unwrap_or(&none), other.get(at).unwrap_or(&none));
        (one != other).then(|| format!("at {at}: {one:?} against {other:?}"))
    })
}

/// The two directories of case files, each with the scripted provider that is the model of this commit's build.
fn directories() -> [(PathBuf, fn() -> ScriptedProvider); 2] {
    [
        (fixtures_dir(), ScriptedProvider::both_versions),
        (fixtures_version_2_dir(), || {
            ScriptedProvider::optional_operations().with_write()
        }),
    ]
}
/// The ledger of the words and the scoreboard, as one test over the two runs of each directory. The scripted provider and
/// a real build of this commit run every case file behind the recorder. Each case file that both pass is answered alike,
/// statement by statement and answer by answer, once names stand for the handles, keys, revisions and work ids that a
/// provider chooses: 83 files. And each of the 64 words that an answer can carry is drawn from both runners by a case
/// file that both pass, or stands in [`NOT_JOINT`] with its reason: 38 and 26.
///
/// Rejects a build that passes a file's own expectations and the run's rules while it answers otherwise than the scripted
/// provider, as the planted faults of this file do; a word of the contract that reaches a real build while the list
/// still says that none does; and a word that the contract gains with no file that draws it from both.
#[test]
fn outside_h465_both_runners_answer_each_shared_file_alike_and_each_word_is_drawn_from_both_or_listed()
 {
    use std::collections::BTreeSet;
    let (mut joint, mut drawn) = (BTreeSet::new(), BTreeSet::new());
    let (mut alike, mut parted) = (0, Vec::new());
    let mut listed_by_reports = Vec::new();
    for (dir, model) in directories() {
        let cases = load_cases(&dir).expect("the cases load");
        let (model, _) = shown(model(), &cases);
        let build = Build::new();
        let (real, mut provider) = shown(build.provider(), &cases);
        provider
            .stop()
            .expect("the last case's gateways close and the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
        // The report's own list of words, `Report::drawn`, names the words that the recorder kept of the run's every case.
        let mut reports = Vec::new();
        for shown in [&model, &real] {
            let kept = shown.words.iter().flatten().map(|word| word.join(" "));
            assert_eq!(shown.listed, kept.collect::<BTreeSet<String>>());
            reports.push(shown.listed.len());
        }
        listed_by_reports.push(reports);
        for (at, case) in cases.iter().enumerate() {
            drawn.extend(model.words[at].iter().cloned());
            drawn.extend(real.words[at].iter().cloned());
            if !(model.passed[at] && real.passed[at]) {
                continue;
            }
            joint.extend(model.words[at].intersection(&real.words[at]).cloned());
            match parts(&model.answers[at], &real.answers[at]) {
                None => alike += 1,
                Some(place) => parted.push(format!("{}: {place}", case.name)),
            }
        }
    }
    assert!(parted.is_empty(), "{parted:#?}");
    // The words that each report lists: the scripted provider's and the real build's, under each directory.
    assert_eq!(listed_by_reports, [[27, 22], [50, 36]]);
    assert_eq!(alike, 83, "the case files that both runners pass");
    let word = |word: &[&str; 3]| word.map(str::to_owned);
    let defined: BTreeSet<Word> = DEFINED.iter().map(word).collect();
    let listed: BTreeSet<Word> = NOT_JOINT.iter().map(|(listed, _)| word(listed)).collect();
    let unknown: Vec<&Word> = drawn.difference(&defined).collect();
    assert!(
        unknown.is_empty(),
        "words that the list of the contract's words lacks: {unknown:?}"
    );
    assert!(
        listed.is_subset(&defined),
        "the ledger names a word that is none of the contract's"
    );
    let now_joint: Vec<&Word> = joint.intersection(&listed).collect();
    assert!(
        now_joint.is_empty(),
        "drawn from both runners and still listed: {now_joint:?}"
    );
    let neither: Vec<&Word> = defined
        .iter()
        .filter(|word| !joint.contains(*word) && !listed.contains(*word))
        .collect();
    assert!(
        neither.is_empty(),
        "drawn from no real build and not listed: {neither:?}"
    );
    assert_eq!((defined.len(), joint.len(), listed.len()), (64, 38, 26));
}

/// The scoreboard's own control, in memory: with each planted fault in turn the scripted provider runs every case file
/// behind the recorder, and the comparison with the unchanged provider parts in every file whose answers the fault
/// changed. In 262 pairs of a fault and a file the case still passes, which is what the comparison holds and the file's
/// expectations and the run's rules do not.
#[test]
fn outside_h465_the_comparison_parts_at_every_planted_fault_that_changed_an_answer() {
    let (mut changed, mut passing) = (0, 0);
    for (dir, model) in directories() {
        let cases = load_cases(&dir).expect("the cases load");
        let (right, _) = shown(model(), &cases);
        for fault in FAULTS {
            let planted = Planted {
                inner: model(),
                fault,
                changed: Vec::new(),
                only: None,
                versions: HashMap::new(),
            };
            let (wrong, planted) = shown(planted, &cases);
            for (at, case) in cases.iter().enumerate() {
                if planted.changed[at] == 0 {
                    continue;
                }
                changed += 1;
                let place = parts(&right.answers[at], &wrong.answers[at]);
                assert!(place.is_some(), "{fault:?} is not seen in {}", case.name);
                passing += u32::from(wrong.passed[at]);
            }
        }
    }
    assert_eq!((changed, passing), (1197, 262));
}
/// Whether a whole run passes with a planted fault, on the scripted provider that lists what this commit's gateway
/// lists (`both_versions`, which serves no `write`, no `capture` and no `host_references`): one line for each directory
/// and fault, with the report's verdict and the counts of cases that passed, failed, were not served, and had an answer
/// changed. A run that passes with changed answers holds the changed member in no file that such a build is served.
#[test]
fn outside_h465_the_planted_faults_that_a_whole_run_passes_on_what_this_build_lists() {
    let Some(out) = out() else { return };
    let mut text = String::new();
    for (set, dir) in [("v1", fixtures_dir()), ("v2", fixtures_version_2_dir())] {
        let cases = load_cases(&dir).expect("the cases load");
        for fault in FAULTS {
            let inner = ScriptedProvider::both_versions();
            let mut planted = Planted {
                inner,
                fault,
                changed: Vec::new(),
                only: None,
                versions: HashMap::new(),
            };
            let report = run(&mut planted, &cases, "outside-h465");
            let count = |wanted: fn(&CaseResult) -> bool| {
                report
                    .cases
                    .iter()
                    .filter(|case| wanted(&case.result))
                    .count()
            };
            let passed = count(|result| *result == CaseResult::Pass);
            let failed = count(|result| matches!(result, CaseResult::Fail { .. }));
            let not_served = count(|result| matches!(result, CaseResult::NotServed { .. }));
            let changed = planted
                .changed
                .iter()
                .filter(|changed| **changed > 0)
                .count();
            let failing: Vec<&str> = (report.cases.iter())
                .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
                .map(|case| case.name.get(..60).unwrap_or(&case.name))
                .collect();
            writeln!(
                text,
                "{set}\t{fault:?}\t{}\t{passed}\t{failed}\t{not_served}\t{changed}\t{}",
                report.passed,
                failing.join(" / ")
            )
            .expect("a line");
        }
    }
    std::fs::write(out.join("planted-runs.tsv"), text).expect("the lines are written");
}
/// Runs the standing run of version 2's directory on a real build with the planted fault, which passes or panics, and then
/// holds a second such build to the scripted provider answer by answer. Returns the count of the run's cases with a
/// changed answer, whether an answer changed in one of the three files of the directory that the standing comparison of
/// the shared cases carries, and the count of files at which the comparison parts.
fn standing_and_compared(fault: Fault) -> (usize, bool, usize) {
    let build = Build::new();
    let mut planted = Planted {
        inner: build.provider(),
        fault,
        changed: Vec::new(),
        only: None,
        versions: HashMap::new(),
    };
    super::version_2::passes_but_for_the_operations_it_does_not_list(&mut planted, "outside-h465");
    planted.inner.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let changed = planted
        .changed
        .iter()
        .filter(|changed| **changed > 0)
        .count();
    let dir = fixtures_version_2_dir();
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    files.sort();
    let carried = [
        "shared-case-2-in-a-repository-under-a-scan-bound.json",
        "shared-case-2-in-a-repository.json",
        "shared-case-3-transient-input.json",
    ];
    let seen = carried.iter().any(|name| {
        let at = files
            .iter()
            .position(|file| file == name)
            .expect("the shared file");
        planted.changed[at] > 0
    });

    let cases = load_cases(&dir).expect("the cases load");
    let model = ScriptedProvider::optional_operations().with_write();
    let (model, _) = shown(model, &cases);
    let build = Build::new();
    let planted = Planted {
        inner: build.provider(),
        fault,
        changed: Vec::new(),
        only: None,
        versions: HashMap::new(),
    };
    let (wrong, mut planted) = shown(planted, &cases);
    planted.inner.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let both = |at: &usize| model.passed[*at] && wrong.passed[*at];
    let parted = (0..cases.len()).filter(both);
    let parted = parted.filter(|at| parts(&model.answers[*at], &wrong.answers[*at]).is_some());
    (changed, seen, parted.count())
}

/// A real build whose Reads carry no label passes the standing run of version 2's directory, since no case file of the
/// directory that this build is served states the label of a Read's content; the run holds two cases of its own beside
/// the 83 files, and each reads a content. Of the standing tests over the case files, the comparison of the shared cases
/// alone sees this build, in one of the three files of the directory that it carries. Held to the scripted provider
/// answer by answer over every file, the build parts in 28.
#[test]
fn outside_h465_a_real_build_whose_reads_carry_no_label_passes_the_standing_run_of_version_2() {
    assert_eq!(
        standing_and_compared(Fault::ReadLabelDropped),
        (30, true, 28)
    );
}

/// A wrong build that every standing test over the case files passes on a real build of this commit: its Reads through
/// an alias that a `reach` mapped carry no label. The standing run of version 2's directory passes, and no answer changes
/// in a file that the comparison of the shared cases carries, since the lane's runner sends no `reach`. Held to the
/// scripted provider answer by answer over every file that both pass, the build parts in each file that reads a content
/// through an alias.
#[test]
fn outside_h465_a_real_build_whose_reads_of_an_alias_carry_no_label_passes_every_standing_run() {
    assert_eq!(
        standing_and_compared(Fault::ReadOfAnAliasLabelDropped),
        (13, false, 13)
    );
}
/// The case files of this seat, `outside/h465/cases`: each states what the ledger and the planted faults showed that no
/// file of the two directories holds. All five pass on the scripted provider. A real build of this commit passes the
/// three that it is served, answer by answer as the scripted provider does, and is not served the two that need a `write`
/// or a `capture`. A build whose Reads carry no label fails the two files of a label, each at its Read, and one whose
/// Reads through an alias carry none fails the file of the alias alone; each of the two passes every file of version 2's
/// directory. A build whose Finds carry no label fails the two files at their Finds.
#[test]
fn outside_h465_the_case_files_of_this_seat_on_both_runners_and_on_two_builds_with_no_label() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../outside/h465/cases");
    let cases = load_cases(&dir).expect("the cases load");
    let names: Vec<&str> = cases.iter().map(|case| &case.name[..24]).collect();
    let model = ScriptedProvider::optional_operations().with_write();
    let (model, _) = shown(model, &cases);
    assert_eq!(model.passed, [true; 5], "{names:?}");
    let words = |shown: &Shown, word: [&str; 3]| {
        let word = word.map(str::to_owned);
        let drew = shown.words.iter().filter(|drawn| drawn.contains(&word));
        drew.count()
    };
    assert_eq!(words(&model, ["capture", "outcome", "unavailable"]), 1);
    assert_eq!(words(&model, ["write", "outcome", "unavailable"]), 1);

    let build = Build::new();
    let (real, mut provider) = shown(build.provider(), &cases);
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    // In the order of the files' names: the capture, the alias's label, the label, the Read behind the loss, the write.
    assert_eq!(real.passed, [false, true, true, true, false], "{names:?}");
    assert_eq!(
        real.not_served,
        [true, false, false, false, true],
        "{names:?}"
    );
    for at in [1, 2, 3] {
        let parted = parts(&model.answers[at], &real.answers[at]);
        assert_eq!(parted, None, "{}", names[at]);
    }
    assert_eq!(words(&real, ["read", "outcome", "unavailable"]), 1);

    let failed_at = |fault: Fault| {
        let build = Build::new();
        let mut planted = Planted {
            inner: build.provider(),
            fault,
            changed: Vec::new(),
            only: None,
            versions: HashMap::new(),
        };
        let report = run(&mut planted, &cases, "outside-h465");
        planted.inner.stop().expect("the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
        assert!(!report.passed);
        let step = |case: &portable_conformance::CaseReport| match case.result {
            CaseResult::Fail { step, .. } => step,
            _ => None,
        };
        report.cases.iter().map(step).collect::<Vec<_>>()
    };
    assert_eq!(
        failed_at(Fault::ReadLabelDropped),
        [None, Some(6), Some(4), Some(3), None]
    );
    assert_eq!(
        failed_at(Fault::ReadOfAnAliasLabelDropped),
        [None, Some(6), None, None, None]
    );
    // A build whose Finds carry no label fails the two files of a label at their Finds.
    assert_eq!(
        failed_at(Fault::FindLabelDropped),
        [None, Some(5), Some(3), None, None]
    );
}
/// The planted faults of a Find and of a Read, each confined to one situation: a version of the binding and a class of the
/// source. Whether a whole run passes with it, on the scripted provider that lists what this commit's gateway lists: one
/// line for each directory, fault and situation in which the fault changed an answer, with the report's verdict, the
/// counts of cases that passed, failed, were not served and had an answer changed, and the files that failed. A run that
/// passes holds the member in that situation in no case file that such a build is served.
#[test]
fn outside_h465_the_planted_faults_by_situation_that_a_whole_run_passes() {
    let Some(out) = out() else { return };
    let situations = [
        (1, "memory"),
        (2, "memory"),
        (2, "other"),
        (1, "host_records"),
        (2, "host_records"),
    ];
    let mut text = String::new();
    for (set, dir) in [("v1", fixtures_dir()), ("v2", fixtures_version_2_dir())] {
        let cases = load_cases(&dir).expect("the cases load");
        let mut files: Vec<String> = std::fs::read_dir(&dir)
            .expect("the directory lists")
            .map(|entry| entry.expect("an entry").file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        files.sort();
        for fault in FAULTS {
            // A Bind tells of no source, so its two faults are confined to nothing and stay out.
            let of_a_bind = [
                Fault::BindListsAFurtherVersion,
                Fault::BindNamesAnotherPrincipal,
            ];
            if of_a_bind.contains(&fault) {
                continue;
            }
            for (version, of) in situations {
                let mut planted = Planted {
                    inner: ScriptedProvider::both_versions(),
                    fault,
                    changed: Vec::new(),
                    only: Some((Some(version), Some(of))),
                    versions: HashMap::new(),
                };
                let report = run(&mut planted, &cases, "outside-h465");
                let changed = planted.changed.iter().filter(|changed| **changed > 0);
                let changed = changed.count();
                if changed == 0 {
                    continue;
                }
                let count = |wanted: fn(&CaseResult) -> bool| {
                    let cases = report.cases.iter();
                    cases.filter(|case| wanted(&case.result)).count()
                };
                let passed = count(|result| *result == CaseResult::Pass);
                let failed = count(|result| matches!(result, CaseResult::Fail { .. }));
                let not_served = count(|result| matches!(result, CaseResult::NotServed { .. }));
                let failing: Vec<&str> = (report.cases.iter().zip(&files))
                    .filter(|(case, _)| matches!(case.result, CaseResult::Fail { .. }))
                    .map(|(_, file)| file.as_str())
                    .collect();
                writeln!(
                    text,
                    "{set}\t{fault:?}\t{version}\t{of}\t{}\t{passed}\t{failed}\t{not_served}\t{changed}\t{}",
                    report.passed,
                    failing.join(" ")
                )
                .expect("a line");
            }
        }
    }
    std::fs::write(out.join("planted-situations.tsv"), text).expect("the lines are written");
}
