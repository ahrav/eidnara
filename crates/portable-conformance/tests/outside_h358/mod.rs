//! Outside seat h358 (explore, system; the source's statement O4.4): the contract version as a parameter of the run.
//!
//! Each case file of the release's directory states `"versions": [1]` in its Binds, so its steps run under version 1
//! alone on every provider. [`offering`] restates loaded cases under another offer, and [`Recording`] keeps each answer
//! of a run with the values that a provider chooses (handles, keys, workspace identities) named by the order of their
//! first sighting, so that two runs of one case set lie side by side; [`differences`] lays two such records against each
//! other. A prototype and a measurement of the seat's own branch, which no gate and no lane of the repository runs.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use portable_conformance::{
    BindExpect, Case, Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement,
    Step, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    LeasedWork, ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

/// The cases with `offer` in the place of version `of` in each Bind's list that holds it, at the same position. Where
/// `bound` is given, each such Bind that expects a binding states that version of it, so that the run holds the
/// provider to the contract's choice: the highest version that both lists hold.
pub fn offering(cases: &[Case], of: u32, offer: &[u32], bound: Option<u32>) -> Vec<Case> {
    let mut cases = cases.to_vec();
    for step in cases.iter_mut().flat_map(|case| &mut case.steps) {
        let Step::Bind(bind) = step else { continue };
        if !bind.versions.contains(&of) {
            continue;
        }
        bind.versions = (bind.versions.iter())
            .flat_map(|&listed| {
                if listed == of {
                    offer.to_vec()
                } else {
                    vec![listed]
                }
            })
            .collect();
        if let (BindExpect::Bound { version, .. }, Some(bound)) = (&mut bind.expect, bound) {
            *version = Some(bound);
        }
    }
    cases
}

/// The cases with a first Bind of version 1 ahead of the first Bind that offers it: the same request on a gateway and a
/// host session of its own, closed at once. The first accepted Bind of a case classes it, so a case that needs a
/// capability which a version 2 binding does not list (a source of derived state, the cautioned source) is classed by
/// that first binding, and the steps behind it can run under another version. Apply it ahead of [`offering`].
pub fn behind_a_first_bind_of_version_1(cases: &[Case]) -> Vec<Case> {
    const FIRST: &str = "h358-first";
    let mut cases = cases.to_vec();
    for case in &mut cases {
        let first = (case.steps.iter()).position(
            |step| matches!(step, Step::Bind(bind) if bind.versions == [1] && matches!(bind.expect, BindExpect::Bound { .. })),
        );
        let Some(first) = first else { continue };
        let Step::Bind(bind) = &case.steps[first] else {
            unreachable!()
        };
        let mut probe = bind.clone();
        probe.gateway = FIRST.into();
        probe.host_session = FIRST.into();
        // The marker 0 keeps `offering` from restating this Bind: it stands for version 1 until `offering` has run.
        probe.versions = vec![0];
        let close = portable_conformance::CloseCall {
            gateway: FIRST.into(),
        };
        case.steps
            .splice(first..first, [Step::Bind(probe), Step::Close(close)]);
    }
    cases
}

/// Puts version 1 back where [`behind_a_first_bind_of_version_1`] left its marker.
pub fn first_binds_restored(mut cases: Vec<Case>) -> Vec<Case> {
    for step in cases.iter_mut().flat_map(|case| &mut case.steps) {
        if let Step::Bind(bind) = step
            && bind.versions == [0]
        {
            bind.versions = vec![1];
        }
    }
    cases
}

/// Every mixed assignment of versions 1 and 2 to the gateways of each case: for a case whose Binds of version 1 alone
/// stand on `g` gateways, the `2^g - 2` cases in which some of those gateways offer version 2 in its place, and state it,
/// and the others keep version 1. A case of one gateway has none. Each case's name ends with its assignment, by gateway
/// in the order of their first such Bind. Two harnesses of one workspace need not know the same version.
pub fn mixes(cases: &[Case]) -> Vec<Case> {
    let mut mixed = Vec::new();
    for case in cases {
        let mut gateways: Vec<&str> = Vec::new();
        for step in &case.steps {
            if let Step::Bind(bind) = step
                && bind.versions == [1]
                && !gateways.contains(&bind.gateway.as_str())
            {
                gateways.push(&bind.gateway);
            }
        }
        for mix in 1..(1_u32 << gateways.len()).saturating_sub(1) {
            let version = |gateway: &str| {
                let place = gateways.iter().position(|named| *named == gateway);
                place.map_or(1, |place| 1 + (mix >> place & 1))
            };
            let mut restated = case.clone();
            let assignment: Vec<String> = (gateways.iter())
                .map(|gateway| format!("{gateway}={}", version(gateway)))
                .collect();
            restated.name = format!("{} [h358: {}]", case.name, assignment.join(" "));
            for step in &mut restated.steps {
                let Step::Bind(bind) = step else { continue };
                if bind.versions != [1] || version(&bind.gateway) == 1 {
                    continue;
                }
                bind.versions = vec![2];
                if let BindExpect::Bound { version, .. } = &mut bind.expect {
                    *version = Some(2);
                }
            }
            mixed.push(restated);
        }
    }
    mixed
}

/// A provider that keeps what the provider inside it answered.
pub struct Recording<P> {
    pub inner: P,
    /// One line a call: the case, the call's place in it, its kind, its gateway and the answer.
    pub lines: Vec<Value>,
    /// The names of the cases that will open a store, in their order: the suite opens one for each case that its check
    /// takes, and for no other.
    pub opening: VecDeque<String>,
    case: String,
    calls: usize,
    /// The key that the Read in hand asks for, which names the record of an answer that holds a revision and no key.
    asked: Option<String>,
    /// The names of the values that the provider chose, by the value, in the case that stands open.
    named: HashMap<String, String>,
}

/// The members whose text a provider chooses anew at each run.
const CHOSEN: [&str; 5] = ["handle", "key", "work_id", "workspace", "write_id"];

impl<P> Recording<P> {
    /// A recorder for one run of `cases`.
    pub fn new(inner: P, cases: &[Case]) -> Self {
        let opening = cases.iter().filter(|case| case.check().is_ok());
        Self {
            inner,
            lines: Vec::new(),
            opening: opening.map(|case| case.name.clone()).collect(),
            case: String::new(),
            calls: 0,
            asked: None,
            named: HashMap::new(),
        }
    }

    /// Names the case whose calls follow.
    fn begin(&mut self, case: &str) {
        self.case = case.to_owned();
        self.calls = 0;
        self.named.clear();
    }

    /// The name of a chosen value: its kind and its place among the values of that kind that the case has shown.
    fn name(&mut self, kind: &str, value: &str) -> String {
        let of_the_kind = format!("{kind}:");
        let shown = self
            .named
            .keys()
            .filter(|held| held.starts_with(&of_the_kind));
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
                let of = members
                    .get("key")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let of = of.or_else(|| self.asked.clone()).unwrap_or_default();
                for (member, value) in members {
                    if member == "request_id" {
                        continue;
                    }
                    let value = match value {
                        Value::String(text) if CHOSEN.contains(&member.as_str()) => {
                            Value::String(self.name(&member, &text))
                        }
                        // A revision is the provider's to choose for its own records, and two of one key are
                        // compared for equality alone: it is named by its key and its value.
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

    fn keep<T: Serialize>(&mut self, call: &str, gateway: &str, answer: &Result<T, ProviderError>) {
        let answer = match answer {
            Ok(answer) => {
                let value = serde_json::to_value(answer).expect("an answer that serializes");
                self.stable(value)
            }
            Err(ProviderError(cause)) => json!({ "provider_error": cause }),
        };
        let line = json!({
            "case": self.case, "n": self.calls, "call": call, "gateway": gateway, "answer": answer,
        });
        self.calls += 1;
        self.lines.push(line);
    }
}

impl<P: Provider> Provider for Recording<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let case = self
            .opening
            .pop_front()
            .expect("a case that its check takes");
        self.begin(&case);
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement);
        if let Ok(Some(stored)) = &stored {
            // A put names its key here, in the order of the case's statements, which is the same on every provider,
            // and each statement that writes names its revision.
            self.name("key", &stored.key);
            self.name("revision", &format!("{}:{}", stored.key, stored.revision));
        }
        stored
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, request);
        self.keep("bind", gateway, &answer);
        answer
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let answer = self.inner.reach(gateway, request);
        self.keep("reach", gateway, &answer);
        answer
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let answer = self.inner.end(gateway, request);
        self.keep("end", gateway, &answer);
        answer
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let answer = self.inner.write(gateway, request);
        self.keep("write", gateway, &answer);
        answer
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let answer = self.inner.capture(gateway, request);
        self.keep("capture", gateway, &answer);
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
        let answer = self.inner.find(gateway, request);
        self.keep("find", gateway, &answer);
        answer
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let answer = self.inner.read(gateway, request);
        self.asked = Some(request.request.key.clone());
        self.keep("read", gateway, &answer);
        self.asked = None;
        answer
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}

/// Where two records part: by the kind of call and the place in its answer, how the first record's value and the
/// second's differ, with the count of the calls that part so and the first four cases among them. A place inside a list
/// is named without its position.
pub fn differences(first: &[Value], second: &[Value]) -> BTreeMap<String, (usize, Vec<String>)> {
    let place = |line: &Value| {
        let case = line["case"].as_str().unwrap_or_default().to_owned();
        (case, line["n"].as_u64().unwrap_or_default())
    };
    let theirs: HashMap<_, _> = second.iter().map(|line| (place(line), line)).collect();
    let ours: HashMap<_, _> = first.iter().map(|line| (place(line), line)).collect();
    let mut found: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    let mut note = |what: String, case: &str| {
        let (count, cases) = found.entry(what).or_default();
        *count += 1;
        if cases.len() < 4 && !cases.iter().any(|named| named == case) {
            cases.push(case.to_owned());
        }
    };
    for line in first {
        let (case, n) = place(line);
        let call = line["call"].as_str().unwrap_or_default();
        let Some(other) = theirs.get(&(case.clone(), n)) else {
            note(
                format!("{call}: the second record holds no call at this place"),
                &case,
            );
            continue;
        };
        if line["call"] != other["call"] {
            note(
                format!("{call}: the second record holds a {} here", other["call"]),
                &case,
            );
            continue;
        }
        let mut parts = Vec::new();
        part(&line["answer"], &other["answer"], String::new(), &mut parts);
        for parted in parts {
            note(format!("{call}{parted}"), &case);
        }
    }
    for line in second {
        let (case, n) = place(line);
        if !ours.contains_key(&(case.clone(), n)) {
            let call = line["call"].as_str().unwrap_or_default();
            note(
                format!("{call}: the first record holds no call at this place"),
                &case,
            );
        }
    }
    found
}

/// A value in few words: a text of at most 72 bytes, a number or a word as it stands, a list by its length.
fn brief(value: &Value) -> String {
    match value {
        Value::String(text) if text.len() > 72 => {
            let cut = (0..=72)
                .rev()
                .find(|&at| text.is_char_boundary(at))
                .unwrap_or(0);
            format!("{:?}...", &text[..cut])
        }
        Value::Array(entries) => format!("[{} entries]", entries.len()),
        Value::Object(_) => "{...}".to_owned(),
        other => other.to_string(),
    }
}

fn part(first: &Value, second: &Value, at: String, parts: &mut Vec<String>) {
    match (first, second) {
        (Value::Object(first), Value::Object(second)) => {
            for (member, value) in first {
                match second.get(member) {
                    Some(other) => part(value, other, format!("{at}.{member}"), parts),
                    None => parts.push(format!("{at}.{member}: {} -> absent", brief(value))),
                }
            }
            for (member, value) in second {
                if !first.contains_key(member) {
                    parts.push(format!("{at}.{member}: absent -> {}", brief(value)));
                }
            }
        }
        (Value::Array(first), Value::Array(second)) => {
            if first.len() != second.len() {
                parts.push(format!("{at}: {} entries -> {}", first.len(), second.len()));
            }
            for (ours, theirs) in first.iter().zip(second) {
                part(ours, theirs, format!("{at}[]"), parts);
            }
        }
        _ if first == second => {}
        _ => parts.push(format!("{at}: {} -> {}", brief(first), brief(second))),
    }
}

/// A variable of the environment that holds something.
pub fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// The cases of the directory that `H358_CASES` names (`v1`, the release's, where it names none; `v2`; or a path), under
/// the offer of `H358_OFFER` (versions with commas between; `1` where it names none) and, where `H358_BOUND` names a
/// version, with that version stated of each binding; where `H358_FIRST` is set, behind a first Bind of version 1; or,
/// where `H358_MIX` is set, every mixed assignment of versions 1 and 2 to the gateways of each case.
pub fn cases_of_the_environment() -> Vec<Case> {
    let dir = match var("H358_CASES").as_deref() {
        None | Some("v1") => portable_conformance::fixtures_dir(),
        Some("v2") => portable_conformance::fixtures_version_2_dir(),
        Some(other) => std::path::PathBuf::from(other),
    };
    let cases = portable_conformance::load_cases(&dir).expect("the case files load");
    let version = |text: &str| text.trim().parse::<u32>().expect("a version");
    let offer = var("H358_OFFER").map_or(vec![1], |offer| offer.split(',').map(version).collect());
    let bound = var("H358_BOUND").map(|bound| version(&bound));
    if var("H358_MIX").is_some() {
        return mixes(&cases);
    }
    let cases = match var("H358_FIRST") {
        Some(_) => behind_a_first_bind_of_version_1(&cases),
        None => cases,
    };
    let of = var("H358_OF").map_or(1, |of| version(&of));
    if offer == [of] && bound.is_none() {
        return first_binds_restored(cases);
    }
    first_binds_restored(offering(&cases, of, &offer, bound))
}

/// One run of `cases` behind a recorder. Writes `<out>.report.json`, the suite's report; `<out>.answers.jsonl`, the
/// recorder's lines; and `<out>.joint.json`, a joint record of the run: what the report names of the host, the build
/// and the contract, the offer that the run was made under, its counts, and the SHA-256 of the recorder's lines, which
/// two runs share exactly where their providers answered every call alike. Prints one line of counts, and hands the
/// provider back.
pub fn measured<P: Provider>(provider: P, cases: &[Case], revision: &str, out: &str) -> P {
    use sha2::Digest as _;
    let began = std::time::Instant::now();
    let mut recording = Recording::new(provider, cases);
    let report = portable_conformance::run(&mut recording, cases, revision);
    let took = began.elapsed();
    assert!(
        recording.opening.is_empty(),
        "a case that its check takes opened no store"
    );
    let text = serde_json::to_string_pretty(&report).expect("the report encodes");
    std::fs::write(format!("{out}.report.json"), text + "\n").expect("the report is written");
    let lines: String = (recording.lines.iter())
        .map(|line| line.to_string() + "\n")
        .collect();
    let answers = format!("{:x}", sha2::Sha256::digest(lines.as_bytes()));
    std::fs::write(format!("{out}.answers.jsonl"), lines).expect("the answers are written");
    let results: Vec<Value> = (report.cases.iter())
        .map(|case| serde_json::to_value(case).expect("a result"))
        .collect();
    let count = |word: &str| results.iter().filter(|case| case["result"] == word).count();
    let refused = (results.iter())
        .filter(|case| case["result"] == "fail" && case["step"].is_null())
        .count();
    let joint = json!({
        "host_revision": report.host_revision,
        "eidnara_build": report.build,
        "contract_version": report.contract_version,
        "bound_versions": report.bound_versions,
        "run": {
            "cases": var("H358_CASES").unwrap_or_else(|| "v1".into()),
            "offer_in_the_place_of": var("H358_OF").unwrap_or_else(|| "1".into()),
            "offer": var("H358_OFFER").unwrap_or_else(|| "as the files state it".into()),
            "behind_a_first_bind_of_version_1": var("H358_FIRST").is_some(),
            "mixed_assignments": var("H358_MIX").is_some(),
        },
        "cases": results.len(),
        "pass": count("pass"),
        "fail_at_a_step": count("fail") - refused,
        "refused_by_the_loader": refused,
        "not_served": count("not_served"),
        "passed": report.passed,
        "answers": { "calls": recording.lines.len(), "sha256": answers },
    });
    let text = serde_json::to_string_pretty(&joint).expect("the joint record encodes");
    std::fs::write(format!("{out}.joint.json"), text + "\n").expect("the joint record is written");
    println!(
        "h358 {out}: {} cases, {} pass, {} fail, {} not served, bound {:?}, passed {}, build {}, {:.1} s, answers {}",
        results.len(),
        count("pass"),
        count("fail"),
        count("not_served"),
        report.bound_versions,
        report.passed,
        report.build,
        took.as_secs_f64(),
        &answers[..16],
    );
    recording.inner
}
