//! Prototype of an outside seat: the release set holds no step with a typed value out of its range, so a provider
//! that clamps a limit or a deadline passes it. A case of the prototype's own fails that provider.

use portable_conformance::{
    Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, StoreState, Stored,
    fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, DEADLINE_MS, FindAnswer, FindRequest, LIMIT, ReadAnswer, ReadRequest,
};

/// The scripted provider behind a wrong reading of "nothing is clamped": a limit and a deadline outside their
/// ranges are served at the nearest bound.
struct Clamping(ScriptedProvider);

impl Provider for Clamping {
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
        self.0.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut clamped = request.clone();
        clamped.request.limit = request.request.limit.clamp(LIMIT.0, LIMIT.1);
        clamped.request.deadline_ms =
            (request.request.deadline_ms).clamp(DEADLINE_MS.0, DEADLINE_MS.1);
        self.0.find(gateway, &clamped)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut clamped = request.clone();
        clamped.request.deadline_ms =
            (request.request.deadline_ms).clamp(DEADLINE_MS.0, DEADLINE_MS.1);
        self.0.read(gateway, &clamped)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }
}

#[test]
fn a_provider_that_clamps_passes_the_release_set_and_fails_a_case_with_values_out_of_range() {
    let release = load_cases(&fixtures_dir()).expect("the case files load");
    let report = run(
        &mut Clamping(ScriptedProvider::new()),
        &release,
        "out-of-range-prototype",
    );
    assert!(
        report.passed,
        "the release set passes a provider that clamps"
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/out-of-range");
    let cases = load_cases(&dir).expect("the case loads");
    let honest = run(
        &mut ScriptedProvider::new(),
        &cases,
        "out-of-range-prototype",
    );
    assert!(honest.passed, "{honest:?}");
    let clamped = run(
        &mut Clamping(ScriptedProvider::new()),
        &cases,
        "out-of-range-prototype",
    );
    println!("{:?}", clamped.cases[0].result);
    assert!(!clamped.passed, "the case fails a provider that clamps");
}
