//! The release's files that state a caution or hide a memory, which no provider over the product is sent, run through
//! the gateway library over the fixture daemon. A prototype of an outside seat (h335, explore, fields): the test is
//! ignored and holds nothing; it writes each file's result on the library beside its result on the scripted provider.
//!
//! The suite sends a caution or a hide only once a Bind answer lists Find on the cautioned source, which the library's
//! does not. [`Listing`] adds that entry to each bound answer and takes a Find's or a Bind's `cautioned` as the
//! scripted provider serves it, as the binding's memory. The library's provider states a caution as the events
//! `mark_stale` and `mark_disputed` of `kernel.commit`, and a hide as `contradict`.

use std::time::Duration;

use portable_conformance::{
    CAUTIONED_SOURCE, Case, Opened, Provider, ProviderError, Quotation, ScriptedProvider, Sent,
    SentCapture, Statement, StoreState, Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Capability, CaptureAnswer, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, LeasedWork, Operation, ReachAnswer, ReachRequest,
    ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use serde_json::{Value, json};

use super::conformance::Library;

/// The library's provider behind a Bind answer that lists Find on the cautioned source.
struct Listing(Library);

/// `sources` without the cautioned source, and whether it stood there.
fn without_cautioned(sources: &[String]) -> (Vec<String>, bool) {
    let kept: Vec<String> = (sources.iter())
        .filter(|source| *source != CAUTIONED_SOURCE)
        .cloned()
        .collect();
    let stood = kept.len() != sources.len();
    (kept, stood)
}

impl Provider for Listing {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let (sources, _) = without_cautioned(&request.request.sources);
        let mut asked = request.request.clone();
        asked.sources = sources;
        let mut answer = self.0.bind(gateway, &super::sequences::sent(asked))?;
        if let BindBody::Bound { capabilities, .. } = &mut answer.body {
            capabilities.push(Capability {
                source: CAUTIONED_SOURCE.to_owned(),
                operations: vec![Operation::Find],
                candidates: false,
                retention: None,
            });
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.0.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.0.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.0.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.0.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.0.infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let (sources, stood) = without_cautioned(&sent.request.sources);
        if !stood || !sources.iter().any(|source| source == "memory") {
            return self.0.find(gateway, sent);
        }
        let mut asked = sent.request.clone();
        asked.sources = sources;
        let mut answer = self.0.find(gateway, &super::sequences::sent(asked))?;
        if let FindBody::Found { results, sources } = &mut answer.body {
            let of_memory = |source: &str| source == "memory";
            let again: Vec<_> = (results.iter())
                .filter(|result| of_memory(&result.source))
                .cloned()
                .map(|mut result| {
                    result.source = CAUTIONED_SOURCE.to_owned();
                    result
                })
                .collect();
            results.extend(again);
            let report = sources.iter().find(|report| of_memory(&report.source));
            let mut report = report.cloned().expect("a report of memory");
            report.source = CAUTIONED_SOURCE.to_owned();
            let at = (sent.request.sources.iter()).position(|source| source == CAUTIONED_SOURCE);
            sources.insert(at.expect("the cautioned source").min(sources.len()), report);
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.0.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.0.bind_wait()
    }
}

/// The release's files that no provider over the product is sent for want of the cautioned source.
const FILES: [&str; 4] = [
    "hide.json",
    "host-records-beside-hidden.json",
    "label-cautioned.json",
    "shared-case-3-fresh-run-behind-a-hide.json",
];

#[test]
#[ignore = "a measurement of a prototype, which holds nothing"]
fn the_files_of_a_caution_and_a_hide_run_through_the_library() {
    let named = |file: &str| -> String {
        let text = std::fs::read_to_string(fixtures_dir().join(file)).expect("a case file");
        let case: Value = serde_json::from_str(&text).expect("a case");
        case["name"].as_str().expect("a case name").to_owned()
    };
    let names = FILES.map(named);
    let cases: Vec<Case> = (load_cases(&fixtures_dir())
        .expect("the case files load")
        .into_iter())
    .filter(|case| names.contains(&case.name))
    .collect();
    assert_eq!(cases.len(), FILES.len());
    let scripted = run(&mut ScriptedProvider::new(), &cases, "unserved-files");
    let library = run(&mut Listing(Library::new()), &cases, "unserved-files");
    let plain = run(&mut Library::new(), &cases, "unserved-files");
    let mut rows = String::new();
    for (at, case) in cases.iter().enumerate() {
        let file = FILES.iter().find(|file| named(file) == case.name);
        let row = json!({
            "file": file, "scripted": scripted.cases[at].result,
            "library_as_it_stands": plain.cases[at].result,
            "library_sent_the_statements": library.cases[at].result,
        });
        println!("{row}");
        rows.push_str(&format!("{row}\n"));
    }
    if let Some(out) = std::env::var_os("SHARED_CASE_MATRIX_OUT") {
        let file = std::path::Path::new(&out).join("unserved-files.jsonl");
        std::fs::write(file, rows).expect("the rows are written");
    }
    // Further case files of the caller's, such as a changed copy of one of the four, on the same two providers.
    if let Some(extra) = std::env::var_os("SHARED_CASE_MATRIX_EXTRA") {
        let cases = load_cases(std::path::Path::new(&extra)).expect("the further files load");
        let scripted = run(&mut ScriptedProvider::new(), &cases, "unserved-files");
        let library = run(&mut Listing(Library::new()), &cases, "unserved-files");
        for (at, case) in cases.iter().enumerate() {
            let row = json!({
                "case": case.name, "scripted": scripted.cases[at].result,
                "library_sent_the_statements": library.cases[at].result,
            });
            println!("{row}");
        }
    }
}
