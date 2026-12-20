//! The case files of the release against the scripted provider: every case passes, the `stale` cases alone go
//! unserved on a provider that does not list the derived source, the files reach every outcome word and
//! refusal, and none holds a key, handle or revision the provider gave.

use std::collections::HashSet;

use portable_conformance::{
    BindExpect, Case, CaseResult, DERIVED_SOURCE, FindExpect, Needed, Opened, Provider,
    ProviderError, ReadWord, Report, ScriptedProvider, Sent, Statement, Step, StoreState, Stored,
    fixtures_dir, load_cases, run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, Freshness, Gap,
    Operation, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
};
use serde_json::Value;

const HOST_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

fn fixtures() -> Vec<Case> {
    load_cases(&fixtures_dir()).expect("the case files load")
}

fn release_run(provider: &mut dyn Provider) -> Report {
    run_dir(provider, &fixtures_dir(), HOST_REVISION).expect("the case files load")
}

fn derived_find() -> Needed {
    Needed {
        source: DERIVED_SOURCE.into(),
        operation: Operation::Find,
    }
}

#[test]
fn every_case_file_passes_on_the_scripted_provider_and_none_goes_unserved() {
    let report = release_run(&mut ScriptedProvider::new());
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert_eq!(report.cases.len(), fixtures().len());
    assert!(report.not_served.is_empty() && report.passed, "{report:?}");
}

#[test]
fn without_the_derived_source_the_stale_cases_alone_go_unserved_and_the_rest_pass() {
    let stale: HashSet<String> = (fixtures().into_iter())
        .filter(|case| case.capability == Some(derived_find()))
        .map(|case| case.name)
        .collect();
    assert!(!stale.is_empty(), "a case names the derived source");
    let report = release_run(&mut ScriptedProvider::without_derived_source());
    for case in &report.cases {
        let expected = if stale.contains(&case.name) {
            CaseResult::NotServed {
                capability: derived_find(),
            }
        } else {
            CaseResult::Pass
        };
        assert_eq!(case.result, expected, "{}", case.name);
    }
    let unserved: HashSet<String> = report
        .not_served
        .iter()
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(unserved, stale);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// What the case files expect, gathered over every step of every file.
#[derive(Default)]
struct Expected {
    bind_refusals: HashSet<String>,
    coverages: Vec<Coverage>,
    no_match: bool,
    find_refused: bool,
    read_words: HashSet<String>,
    read_refused: bool,
}

fn expected(cases: &[Case]) -> Expected {
    let mut expected = Expected::default();
    for step in cases.iter().flat_map(|case| &case.steps) {
        match step {
            Step::Bind(bind) => {
                if let BindExpect::Refused(refusal) = bind.expect {
                    expected.bind_refusals.insert(format!("{refusal:?}"));
                }
            }
            Step::Find(find) => {
                let FindExpect {
                    refused,
                    count,
                    sources,
                    ..
                } = &find.expect;
                expected.find_refused |= *refused == Some(Refusal::MalformedRequest);
                let reports = sources.iter().flatten();
                expected.no_match |= *count == Some(0)
                    && sources.is_some()
                    && (reports.clone())
                        .all(|report| matches!(report.coverage, Coverage::Complete { .. }));
                expected
                    .coverages
                    .extend(reports.map(|report| report.coverage));
            }
            Step::Read(read) => {
                expected.read_refused |= read.expect.refused == Some(Refusal::MalformedRequest);
                if let Some(word) = read.expect.outcome {
                    expected.read_words.insert(format!("{word:?}"));
                }
            }
            _ => {}
        }
    }
    expected
}

#[test]
fn the_case_files_reach_every_outcome_word_gap_and_refusal_a_provider_of_the_release_reaches() {
    let expected = expected(&fixtures());
    let reached = |coverage: Coverage| expected.coverages.contains(&coverage);
    let current = Freshness::Current;
    assert!(reached(Coverage::Complete { freshness: current }));
    assert!(reached(Coverage::Complete {
        freshness: Freshness::Stale
    }));
    assert!(reached(Coverage::Partial {
        gap: Gap::ScanBound,
        freshness: current
    }));
    assert!(reached(Coverage::Denied) && reached(Coverage::Unavailable));
    assert!(expected.no_match, "a case expects no match");
    assert!(expected.find_refused && expected.read_refused);
    let words = [
        ReadWord::Content,
        ReadWord::Changed,
        ReadWord::Missing,
        ReadWord::Denied,
        ReadWord::Unavailable,
    ];
    let words: HashSet<String> = words.iter().map(|word| format!("{word:?}")).collect();
    assert_eq!(expected.read_words, words);
    let refusals = [
        Refusal::MalformedRequest,
        Refusal::AlreadyBound,
        Refusal::UnsupportedVersion,
        Refusal::DirectoryUnresolved,
        Refusal::DaemonUnreachable,
    ];
    let refusals: HashSet<String> = refusals.iter().map(|word| format!("{word:?}")).collect();
    assert_eq!(expected.bind_refusals, refusals);
}

/// A provider that passes every call to the scripted one and keeps each key, handle and revision it answers.
#[derive(Default)]
struct Recording {
    inner: ScriptedProvider,
    names: HashSet<String>,
    revisions: HashSet<u64>,
}

impl Recording {
    fn pair(&mut self, key: &str, revision: u64) {
        self.names.insert(key.to_owned());
        self.revisions.insert(revision);
    }
}

impl Provider for Recording {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        if let Some(stored) = &stored {
            self.pair(&stored.key, stored.revision);
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, request)?;
        if let BindBody::Bound { handle, .. } = &answer.body {
            self.names.insert(handle.clone());
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let answer = self.inner.find(gateway, request)?;
        if let FindBody::Found { results, .. } = &answer.body {
            for result in results {
                self.pair(&result.key, result.revision);
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let answer = self.inner.read(gateway, request)?;
        match &answer.body {
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => self.pair(key, *revision),
            ReadBody::Answered(ReadOutcome::Content { revision, .. }) => {
                self.revisions.insert(*revision);
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// Pushes every string and every number of a JSON value.
fn values<'v>(value: &'v Value, strings: &mut Vec<&'v str>, numbers: &mut Vec<u64>) {
    match value {
        Value::String(text) => strings.push(text),
        Value::Number(number) => numbers.extend(number.as_u64()),
        Value::Array(entries) => entries
            .iter()
            .for_each(|entry| values(entry, strings, numbers)),
        Value::Object(members) => members.iter().for_each(|(name, member)| {
            strings.push(name);
            values(member, strings, numbers);
        }),
        Value::Bool(_) | Value::Null => {}
    }
}

#[test]
fn no_case_file_holds_a_key_handle_or_revision_the_provider_gave() {
    let mut recording = Recording::default();
    assert!(release_run(&mut recording).passed);
    assert!(!recording.names.is_empty() && !recording.revisions.is_empty());
    for entry in std::fs::read_dir(fixtures_dir()).expect("the fixtures directory reads") {
        let path = entry.expect("an entry reads").path();
        let text = std::fs::read_to_string(&path).expect("a case file reads");
        let value: Value = serde_json::from_str(&text).expect("a case file parses");
        let (mut strings, mut numbers) = (Vec::new(), Vec::new());
        values(&value, &mut strings, &mut numbers);
        let named = |text: &&str| {
            recording
                .names
                .iter()
                .any(|name| text.contains(name.as_str()))
        };
        assert!(
            !strings.iter().any(named),
            "{} holds a key or a handle",
            path.display()
        );
        let revision = numbers
            .iter()
            .find(|number| recording.revisions.contains(number));
        assert_eq!(revision, None, "{} holds a revision", path.display());
    }
}
