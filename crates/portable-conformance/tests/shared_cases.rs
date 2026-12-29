//! The shared acceptance cases 2 (cross-harness correction) and 3 (replay versus fresh work) of the host system's
//! text, as far as a case file states the provider's half of each: the files of `fixtures-shared-cases/` against the
//! scripted provider. `crates/daemon/tests/portable_build/shared_cases.rs` runs the same files on a real build.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use portable_conformance::{
    CAUTIONED_SOURCE, CaseResult, DERIVED_SOURCE, Needed, Opened, Provider, ProviderError, Report,
    ScriptedProvider, Sent, Statement, StoreState, Stored, fixtures_dir, fixtures_version_2_dir,
    run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CONTRACT_VERSION_2, EndAnswer, EndRequest, FindAnswer,
    FindRequest, Operation, ReachAnswer, ReachRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, WriteAnswer, WriteRequest,
};

const HOST_REVISION: &str = "shared-cases";

fn shared_cases_dir() -> PathBuf {
    fixtures_dir().join("../fixtures-shared-cases")
}

/// The head of a shared case's name, which names its case and its setting.
fn head(name: &str) -> &str {
    name.split(':').next().unwrap_or_default()
}

/// The cases of a run that were not served, each by the head of its name with the capability it lacked, after a check
/// that every other case of the eleven passed.
fn not_served(report: &Report) -> Vec<(&str, &Needed)> {
    let failed: Vec<_> = (report.cases.iter())
        .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(report.cases.len(), 11);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
    (report.not_served.iter())
        .map(|case| (head(&case.case), &case.capability))
        .collect()
}

fn needed(source: &str, operation: Operation) -> Needed {
    let source = source.to_owned();
    Needed { source, operation }
}

/// Each shared case passes on the scripted provider that serves both versions, but the second harness's own
/// correction, which waits for a provider that lists `write` on `memory`.
#[test]
fn every_shared_case_passes_on_the_scripted_provider_but_the_write_it_does_not_serve() {
    let mut provider = ScriptedProvider::both_versions();
    let report =
        run_dir(&mut provider, &shared_cases_dir(), HOST_REVISION).expect("the cases load");
    let write = needed("memory", Operation::Write);
    assert_eq!(
        not_served(&report),
        [("shared case 2, the second harness's own correction", &write)]
    );
}

/// On a provider that lists `memory` alone, as a build of release 1 does, the delayed search, the hidden record and
/// the transient input go unserved beside the write, and the seven cases that need Find and Read on `memory` alone pass.
#[test]
fn on_a_provider_that_lists_memory_alone_four_shared_cases_go_unserved() {
    let mut provider = ScriptedProvider::memory_only().with_version_2();
    let report =
        run_dir(&mut provider, &shared_cases_dir(), HOST_REVISION).expect("the cases load");
    let derived = needed(DERIVED_SOURCE, Operation::Find);
    let write = needed("memory", Operation::Write);
    let cautioned = needed(CAUTIONED_SOURCE, Operation::Find);
    let hosted = needed("host_records", Operation::Find);
    assert_eq!(
        not_served(&report),
        [
            ("shared case 2, a delayed search", &derived),
            ("shared case 2, the second harness's own correction", &write),
            (
                "shared case 3, a fresh run behind a restriction of the record's class",
                &cautioned
            ),
            ("shared case 3, a transient input", &hosted),
        ]
    );
}

/// A rule of the two shared cases that a provider breaks, each one that every case file of the release and of
/// version 2 passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Read answered from the copy that the derived source searches: once a store state has put a source behind, a
    /// Read of a pair that was answered `content` ahead of that state answers that content again where the records
    /// answer `changed`.
    ReadsItsCopy,
    /// The principal of an existing project's first binding of version 2 taken for each later one, so that a
    /// principal's own note of a project is served to every principal that maps the project.
    OneReaderOfAProject,
}

/// The scripted provider with one planted fault.
struct Planted {
    inner: ScriptedProvider,
    fault: Fault,
    behind: bool,
    copied: HashMap<(String, u64), ReadOutcome>,
    /// The principal of the first binding of version 2 that mapped each directory.
    readers: HashMap<String, String>,
}

impl Planted {
    fn over(inner: ScriptedProvider, fault: Fault) -> Self {
        Self {
            inner,
            fault,
            behind: false,
            copied: HashMap::new(),
            readers: HashMap::new(),
        }
    }
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.behind = false;
        self.copied.clear();
        self.readers.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.behind |= matches!(state, StoreState::Behind { .. });
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let asked = sent.request.principal.clone();
        let mapped =
            sent.request.existing_project && sent.request.versions.contains(&CONTRACT_VERSION_2);
        if let (Fault::OneReaderOfAProject, true, Some(directory)) =
            (self.fault, mapped, &sent.request.directory)
        {
            let first = self.readers.entry(directory.clone());
            sent.request
                .principal
                .clone_from(first.or_insert_with(|| asked.clone()));
        }
        let mut answer = self.inner.bind(gateway, &sent)?;
        if let BindBody::Bound { scope, .. } = &mut answer.body {
            scope.principal = asked;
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

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.inner.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        if self.fault != Fault::ReadsItsCopy {
            return Ok(answer);
        }
        let pair = (sent.request.key.clone(), sent.request.revision);
        match &answer.body {
            ReadBody::Answered(outcome @ ReadOutcome::Content { .. }) if !self.behind => {
                self.copied.insert(pair, outcome.clone());
            }
            ReadBody::Answered(ReadOutcome::Changed { .. }) if self.behind => {
                if let Some(copied) = self.copied.get(&pair) {
                    answer.body = ReadBody::Answered(copied.clone());
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// The failed cases of a run of `dir` on the scripted provider with `fault`, each by the head of its name with the
/// step that failed and the reason, where the provider serves version 2 beside version 1 but for the release's files.
fn failures(dir: &Path, fault: Fault) -> Vec<(String, Option<usize>, String)> {
    let inner = if dir == fixtures_dir() {
        ScriptedProvider::new()
    } else {
        ScriptedProvider::both_versions()
    };
    let mut provider = Planted::over(inner, fault);
    let report = run_dir(&mut provider, dir, HOST_REVISION).expect("the cases load");
    (report.cases.iter())
        .filter_map(|case| match &case.result {
            CaseResult::Fail { step, reason } => {
                Some((head(&case.name).to_owned(), *step, reason.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Each planted fault passes every case file of the release and of version 2, and fails the shared cases that state
/// the rule it breaks, each at the step that states it, and no other shared case. A delayed result that a Read serves
/// as current fails the delayed search at its Read of the pair held from ahead of the correction: the release's four
/// `stale` files send no Read behind the copy. A principal's own note of an existing project served to another
/// principal fails the two cases in a repository that hold such a note, each at the other user's first Find: the one
/// file of version 2 that holds such a note binds no existing project.
#[test]
fn each_planted_fault_passes_the_release_and_version_2_and_fails_its_shared_cases() {
    let reads = "the content's revision is not the memory's latest";
    let finds = "a result is hidden or retired, past a field's bound, or lies in a workspace the binding does not \
                 reach by the result's source";
    let delayed = [("shared case 2, a delayed search", 13)];
    let in_a_repository = [
        ("shared case 2, in a repository under a scan bound", 6),
        ("shared case 2, in a repository", 9),
    ];
    for (fault, cases, reason) in [
        (Fault::ReadsItsCopy, delayed.as_slice(), reads),
        (
            Fault::OneReaderOfAProject,
            in_a_repository.as_slice(),
            finds,
        ),
    ] {
        assert_eq!(failures(&fixtures_dir(), fault), [], "{fault:?}");
        assert_eq!(failures(&fixtures_version_2_dir(), fault), [], "{fault:?}");
        let failed: Vec<(String, Option<usize>, String)> = (cases.iter())
            .map(|(case, step)| ((*case).to_owned(), Some(*step), reason.to_owned()))
            .collect();
        assert_eq!(failures(&shared_cases_dir(), fault), failed, "{fault:?}");
    }
}
