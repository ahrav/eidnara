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
    /// what a Bind lists, which two providers may list differently. `asked` is the key that the request named.
    fn named(&mut self, value: &mut Value, asked: Option<&str>) {
        match value {
            Value::Array(entries) => {
                for entry in entries {
                    self.named(entry, asked);
                }
            }
            Value::Object(members) => {
                for dropped in ["request_id", "capabilities", "unsupported"] {
                    members.remove(dropped);
                }
                let key = members.get("key").and_then(Value::as_str);
                let of = key.or(asked).map(str::to_owned);
                let revision = members.get("revision").and_then(Value::as_u64);
                if let (Some(of), Some(revision)) = (of, revision) {
                    let named = self.revision(&of, revision);
                    members.insert("revision".to_owned(), Value::String(named));
                }
                for (member, kind) in [("key", 'K'), ("handle", 'H'), ("work_id", 'W')] {
                    if let Some(Value::String(chosen)) = members.get(member) {
                        let named = self.name(kind, &chosen.clone());
                        members.insert(member.to_owned(), Value::String(named));
                    }
                }
                for (_, member) in members.iter_mut() {
                    self.named(member, asked);
                }
            }
            _ => {}
        }
    }

    /// Keeps an answer of the case, in its order.
    fn keep<T: serde::Serialize>(
        &mut self,
        operation: &str,
        gateway: &str,
        asked: Option<&str>,
        answer: &Result<T, ProviderError>,
    ) {
        let mut value = match answer {
            Ok(answer) => serde_json::to_value(answer).unwrap_or(Value::Null),
            Err(_) => Value::String("provider_error".to_owned()),
        };
        self.named(&mut value, asked);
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
        self.keep("write", gateway, None, &answer);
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
        self.keep("read", gateway, Some(&request.request.key), &answer);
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
