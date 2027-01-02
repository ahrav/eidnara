//! The suite of the release at whose commit this crate stands, over that release's own cases of versions 1 and 2, on
//! the build that its one argument gives: a JSON object of the `launcher`, the `data_root`, the `start_args` and the
//! `env` of a `Launch`, and of the sources that it `passes_over`. It prints the suite's `report` and what it
//! `passed_over`. The test beside it puts this file among the examples of the release's crate, and nothing else builds
//! it.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use portable_conformance::{
    BuildProvider, Launch, Opened, Provider, ProviderError, Sent, SentCapture, Statement,
    StoreState, Stored, fixtures_dir, fixtures_version_2_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CONTRACT_VERSION_2, Capability, CaptureAnswer, EndAnswer,
    EndRequest, FindAnswer, FindRequest, ReachAnswer, ReachRequest, ReadAnswer, ReadRequest,
    WriteAnswer, WriteRequest,
};
use serde_json::{Value, json};

/// The build, and its answers to a Bind of version 2 without the capabilities of the sources in `passes_over`. The
/// suite ends a case at the first thing that it refuses, so one capability too many would hide what each later step
/// answers. `passed_over` holds what was taken out of each such answer, each list once: a build that lists the same at
/// every Bind leaves one.
struct PassingOver {
    build: BuildProvider,
    passes_over: BTreeSet<String>,
    passed_over: BTreeSet<String>,
}

impl Provider for PassingOver {
    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut answer = self.build.bind(gateway, request)?;
        if let BindBody::Bound {
            version: CONTRACT_VERSION_2,
            capabilities,
            ..
        } = &mut answer.body
        {
            let (over, kept) = (std::mem::take(capabilities).into_iter())
                .partition(|capability| self.passes_over.contains(&capability.source));
            *capabilities = kept;
            let over: Vec<Capability> = over;
            self.passed_over.insert(json!(over).to_string());
        }
        Ok(answer)
    }

    fn build_identity(&self) -> String {
        self.build.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.build.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.build.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.build.set_store(state)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.build.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.build.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.build.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.build.capture(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.build.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.build.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.build.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.build.bind_wait()
    }
}

fn main() {
    let given = std::env::args().nth(1).expect("the build, as JSON");
    let given: Value = serde_json::from_str(&given).expect("JSON");
    let text = |value: &Value| value.as_str().expect("a string").to_owned();
    let list = |name: &str| given[name].as_array().expect("a list").iter().map(text);
    let env = given["env"].as_object().expect("an object");
    let launch = Launch {
        launcher: text(&given["launcher"]).into(),
        start_args: list("start_args").map(Into::into).collect(),
        env: (env.iter())
            .map(|(name, value)| (name.into(), text(value).into()))
            .collect(),
    };
    let data_root = text(&given["data_root"]);
    let mut provider = PassingOver {
        build: BuildProvider::new(launch, Path::new(&data_root)).expect("the provider"),
        passes_over: list("passes_over").collect(),
        passed_over: BTreeSet::new(),
    };
    let dirs = [fixtures_dir(), fixtures_version_2_dir()];
    let cases = (dirs.iter())
        .flat_map(|dir| load_cases(dir).expect("the case files load"))
        .collect::<Vec<_>>();
    let report = run(&mut provider, &cases, "the last release");
    provider.build.stop().expect("the daemon stops");
    println!(
        "{}",
        json!({"report": report, "passed_over": provider.passed_over})
    );
}
