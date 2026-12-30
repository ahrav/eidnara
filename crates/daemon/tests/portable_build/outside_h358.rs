//! Outside seat h358 (explore, system; the source's statement O4.4): the release's case files under each offer of
//! versions on a real build of this commit, started as the lane of this file's parent starts it, with a configuration
//! directory of the run's own beside its data root. The environment names the run; with no `H358_OUT` the test does
//! nothing. No gate and no lane runs it.

#[allow(dead_code)]
#[path = "../../../portable-conformance/tests/outside_h358/mod.rs"]
mod shared;

use std::os::unix::fs::DirBuilderExt as _;

use portable_conformance::BuildProvider;

use super::Build;

#[test]
fn h358_run_on_a_real_build() {
    let Some(out) = shared::var("H358_OUT") else {
        return;
    };
    let cases = shared::cases_of_the_environment();
    let revision = shared::var("H358_HOST_REVISION").unwrap_or_else(|| "outside-h358".into());
    let build = Build::new();
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    let provider = BuildProvider::new(launch, &build.scratch.path().join("link"));
    let mut provider = shared::measured(provider.expect("the provider"), &cases, &revision, &out);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

#[path = "outside_h358_stating.rs"]
mod stating;

use std::collections::HashSet;
use std::time::Duration;

use portable_conformance::{
    CAUTIONED_SOURCE, Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement,
    StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Capability, CaptureAnswer, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, LeasedWork, Operation, ReachAnswer, ReachRequest,
    ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};

/// `P` behind a Bind answer of version 1 that lists Find on the cautioned source, so that the suite sends it a caution
/// and a hide, which it sends only once a Bind answer lists that entry. The device of the outside seat h335's prototype
/// (`shared_case_matrix/listing.rs` on `eid-outside/eid-1/outside-h335-fields`), narrowed to the Binds that offer version
/// 1 alone: such a Bind is sent without the source, and a Find of its gateway that asks the source beside `memory` is
/// answered as the scripted provider serves it, from the binding's memory. Every other Bind, and each call of its
/// gateway, goes to `P` as it stands, so a version 2 binding is the build's own in every member.
struct Listing<P> {
    inner: P,
    /// The gateways whose standing Bind offered version 1 alone.
    of_version_1: HashSet<String>,
}

/// `sources` without the cautioned source, and whether it stood there.
fn without_cautioned(sources: &[String]) -> (Vec<String>, bool) {
    let kept: Vec<String> = (sources.iter())
        .filter(|source| *source != CAUTIONED_SOURCE)
        .cloned()
        .collect();
    let stood = kept.len() != sources.len();
    (kept, stood)
}

impl<P: Provider> Provider for Listing<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.of_version_1.clear();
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
        if request.request.versions != [1] {
            self.of_version_1.remove(gateway);
            return self.inner.bind(gateway, request);
        }
        let mut asked = request.clone();
        asked.request.sources = without_cautioned(&request.request.sources).0;
        let mut answer = self.inner.bind(gateway, &asked)?;
        if let BindBody::Bound { capabilities, .. } = &mut answer.body {
            self.of_version_1.insert(gateway.to_owned());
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

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let (sources, stood) = without_cautioned(&request.request.sources);
        let of_memory = |source: &str| source == "memory";
        if !self.of_version_1.contains(gateway)
            || !stood
            || !sources.iter().any(|source| of_memory(source))
        {
            return self.inner.find(gateway, request);
        }
        let mut asked = request.clone();
        asked.request.sources = sources;
        let mut answer = self.inner.find(gateway, &asked)?;
        if let FindBody::Found { results, sources } = &mut answer.body {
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
            let asked = &request.request.sources;
            let at = asked.iter().position(|source| source == CAUTIONED_SOURCE);
            sources.insert(at.expect("the cautioned source").min(sources.len()), report);
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.of_version_1.remove(gateway);
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}

/// The run of [`h358_run_on_a_real_build`] on a real build that is told a caution and a hide through the product's
/// commit route, behind a Bind answer of version 1 that lists the cautioned source.
#[test]
fn h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide() {
    let Some(out) = shared::var("H358_OUT") else {
        return;
    };
    let cases = shared::cases_of_the_environment();
    let revision = shared::var("H358_HOST_REVISION").unwrap_or_else(|| "outside-h358".into());
    let build = Build::new();
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    let provider = BuildProvider::new(launch, &build.scratch.path().join("link"));
    let provider = Listing {
        inner: stating::Stating::new(provider.expect("the provider"), &build.data_root()),
        of_version_1: HashSet::new(),
    };
    let mut provider = shared::measured(provider, &cases, &revision, &out);
    (provider.inner.stop()).expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

/// The answers of one run of `cases` on a real build of its own, as the recorder keeps them, beside the run's report.
fn recorded_on_a_real_build(
    cases: &[portable_conformance::Case],
) -> (portable_conformance::Report, Vec<serde_json::Value>) {
    let build = Build::new();
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    let provider = BuildProvider::new(launch, &build.scratch.path().join("link"));
    let mut recording = shared::Recording::new(provider.expect("the provider"), cases);
    let report = portable_conformance::run(&mut recording, cases, "outside-h358");
    (recording.inner.stop()).expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    (report, recording.lines)
}

/// What the contract says with no version, or of version 1, holds for version 2 too, on a real build: with `[2]` in
/// the place of `[1]` in every Bind of the release's case files, the real build gives each case the result that the
/// scripted provider of both versions gives it, and every answer that the scripted provider gives, in each member that
/// the recorder keeps; and its answers under version 2 differ from its answers to the files as they stand in what
/// version 2 adds alone: the answer's `version`, a capability's `retention` and a result's `provenance`. Rejects a build
/// whose version 2 binding ranks, labels, cuts or reports a case of the release otherwise than its version 1 binding.
#[test]
fn the_release_cases_answer_under_version_2_as_under_version_1_and_as_on_the_scripted_provider() {
    use portable_conformance::{CaseResult, ScriptedProvider};
    let cases = portable_conformance::load_cases(&portable_conformance::fixtures_dir());
    let cases = cases.expect("the case files load");
    let under_2 = shared::offering(&cases, 1, &[2], Some(2));
    let (as_they_stand, of_version_1) = recorded_on_a_real_build(&cases);
    let (real, of_version_2) = recorded_on_a_real_build(&under_2);
    let mut scripted = shared::Recording::new(ScriptedProvider::both_versions(), &under_2);
    let on_scripted = portable_conformance::run(&mut scripted, &under_2, "outside-h358");
    assert_eq!(real.cases, on_scripted.cases);
    let passed = |report: &portable_conformance::Report| {
        (report.cases.iter())
            .filter(|case| case.result == CaseResult::Pass)
            .count()
    };
    assert_eq!((passed(&as_they_stand), passed(&real)), (40, 40));
    let between_providers = shared::differences(&scripted.lines, &of_version_2);
    assert!(between_providers.is_empty(), "{between_providers:#?}");
    let added = [
        "bind.version: 1 -> 2",
        "bind.capabilities[].retention: absent -> \"durable\"",
        "bind.capabilities[].retention: absent -> \"transient\"",
        "find.results[].provenance: absent -> {...}",
        // The first Bind of each case that the build is not served under version 1, which the loader refuses under 2.
        "bind: the second record holds no call at this place",
    ];
    for (what, (count, cases)) in shared::differences(&of_version_1, &of_version_2) {
        assert!(
            added.contains(&what.as_str()),
            "{count} of {what} in {cases:?}"
        );
    }
}

/// The run of [`h358_run_on_a_real_build`] on a build of another commit: `H358_HOST_BIN` names its `eidnara-host`, and
/// the seeder that the lane's own variable names is that commit's too, since a seeder writes its own commit's store. The
/// launcher is made as the lane makes its own, with the binary's path and digest in its text, so the report's `build`
/// moves with the binary. With no `H358_HOST_BIN` the test does nothing.
#[test]
fn h358_run_on_a_build_of_another_commit() {
    let (Some(out), Some(host)) = (shared::var("H358_OUT"), shared::var("H358_HOST_BIN")) else {
        return;
    };
    let cases = shared::cases_of_the_environment();
    let revision = shared::var("H358_HOST_REVISION").unwrap_or_else(|| "outside-h358".into());
    let build = Build::new();
    let scratch = build.scratch.path();
    let config = scratch.join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let digest = std::process::Command::new("sha256sum").arg(&host).output();
    let digest = String::from_utf8(digest.expect("`sha256sum` runs").stdout).expect("a digest");
    let digest = digest
        .split_whitespace()
        .next()
        .expect("a digest")
        .to_owned();
    let seeder = super::shell_word(super::test_seeder().to_str().expect("a UTF-8 path"));
    let text = format!(
        "#!/bin/sh\n# eidnara-host: sha256 {digest}\nif [ \"$1 $2\" = 'gateway --seed' ]; then\n  exec {seeder} \"$@\"\nfi\nexec {} \"$@\"\n",
        super::shell_word(&host)
    );
    let (written, launcher) = (
        scratch.join("h358-launcher.sh"),
        scratch.join("h358-launcher"),
    );
    std::fs::write(&written, text).expect("the launcher's text");
    // Another process makes the program, as the lane's own launcher is made.
    let made = (std::process::Command::new("install").args(["-T", "-m", "700"]))
        .args([&written, &launcher])
        .status();
    assert!(made.expect("`install` runs").success());
    let launch = portable_conformance::Launch {
        launcher,
        start_args: vec![
            "--payload-dir".into(),
            scratch.join("payload").into_os_string(),
        ],
        env: vec![
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
            ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ("XDG_CONFIG_HOME".into(), config.into_os_string()),
        ],
    };
    let provider = BuildProvider::new(launch, &scratch.join("link"));
    let mut provider = shared::measured(provider.expect("the provider"), &cases, &revision, &out);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    let status = std::process::Command::new(&host)
        .arg("status")
        .env_clear()
        .env("XDG_DATA_HOME", build.data_root())
        .output()
        .expect("status runs");
    let status: serde_json::Value =
        serde_json::from_slice(&status.stdout).expect("status prints JSON");
    assert_eq!(
        status["state"], "stopped",
        "the run left its daemon running"
    );
}
