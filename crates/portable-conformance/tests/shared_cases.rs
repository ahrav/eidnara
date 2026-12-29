//! The shared acceptance cases 2 (cross-harness correction) and 3 (replay versus fresh work) of the host system's
//! text, as far as a case file states the provider's half of each, against the scripted provider and against the
//! pinned build of release 1. The files stand in two directories, as the release's and version 2's do: those of
//! `fixtures-shared-cases/` bind version 1 alone, so a provider of version 1 alone runs that directory whole, and those
//! of `fixtures-shared-cases-version-2/` bind version 2. `crates/daemon/tests/portable_build/shared_cases.rs` runs both
//! on a real build of this commit.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use portable_conformance::{
    CAUTIONED_SOURCE, CaseResult, DERIVED_SOURCE, Needed, Opened, Provider, ProviderError,
    ScriptedProvider, Sent, Statement, StoreState, Stored, fixtures_dir, fixtures_version_2_dir,
    run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CONTRACT_VERSION_2, EndAnswer, EndRequest, FindAnswer,
    FindRequest, Operation, ReachAnswer, ReachRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, WriteAnswer, WriteRequest,
};

const HOST_REVISION: &str = "shared-cases";

/// The shared cases whose Binds offer version 1 alone.
fn shared_cases_dir() -> PathBuf {
    fixtures_dir().join("../fixtures-shared-cases")
}

/// The shared cases whose Binds offer version 2.
fn shared_cases_version_2_dir() -> PathBuf {
    fixtures_dir().join("../fixtures-shared-cases-version-2")
}

/// The head of a shared case's name, which names its case and its setting.
fn head(name: &str) -> &str {
    name.split(':').next().unwrap_or_default()
}

/// The cases of `dir` that `provider` did not serve, each by the head of its name with the capability it lacked, after
/// a check that the directory holds `count` cases and that every other one passed.
fn not_served(provider: &mut dyn Provider, dir: &Path, count: usize) -> Vec<(String, Needed)> {
    let report = run_dir(provider, dir, HOST_REVISION).expect("the cases load");
    let failed: Vec<_> = (report.cases.iter())
        .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(report.cases.len(), count);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
    (report.not_served.iter())
        .map(|case| (head(&case.case).to_owned(), case.capability.clone()))
        .collect()
}

fn needs(case: &str, source: &str, operation: Operation) -> (String, Needed) {
    let source = source.to_owned();
    (case.to_owned(), Needed { source, operation })
}

/// Each shared case passes on the scripted provider, the six of version 1 on the provider of the release's tests and
/// the five of version 2 on the one that serves both versions, but the second harness's own correction, which waits
/// for a provider that lists `write` on `memory`.
#[test]
fn every_shared_case_passes_on_the_scripted_provider_but_the_write_it_does_not_serve() {
    let mut provider = ScriptedProvider::new();
    assert_eq!(not_served(&mut provider, &shared_cases_dir(), 6), []);
    let mut provider = ScriptedProvider::both_versions();
    let write = "shared case 2, the second harness's own correction";
    assert_eq!(
        not_served(&mut provider, &shared_cases_version_2_dir(), 5),
        [needs(write, "memory", Operation::Write)]
    );
}

/// On a provider that lists `memory` alone, as a build of release 1 does, the delayed search and the hidden record of
/// version 1 and the transient input of version 2 go unserved beside the write, and the seven cases that need Find and
/// Read on `memory` alone pass.
#[test]
fn on_a_provider_that_lists_memory_alone_four_shared_cases_go_unserved() {
    let mut provider = ScriptedProvider::memory_only();
    let hidden = "shared case 3, a fresh run behind a restriction of the record's class";
    assert_eq!(
        not_served(&mut provider, &shared_cases_dir(), 6),
        [
            needs(
                "shared case 2, a delayed search",
                DERIVED_SOURCE,
                Operation::Find
            ),
            needs(hidden, CAUTIONED_SOURCE, Operation::Find),
        ]
    );
    let mut provider = ScriptedProvider::memory_only().with_version_2();
    let write = "shared case 2, the second harness's own correction";
    assert_eq!(
        not_served(&mut provider, &shared_cases_version_2_dir(), 5),
        [
            needs(write, "memory", Operation::Write),
            needs(
                "shared case 3, a transient input",
                "host_records",
                Operation::Find
            ),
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
/// step that failed and the reason. The provider serves version 1 alone for the two directories of that version, as
/// the release's tests run them, and both versions for the other two.
fn failures(dir: &Path, fault: Fault) -> Vec<(String, Option<usize>, String)> {
    let inner = if dir == fixtures_dir() || dir == shared_cases_dir() {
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
    let none: [(&str, usize); 0] = [];
    for (fault, of_version_1, of_version_2, reason) in [
        (
            Fault::ReadsItsCopy,
            delayed.as_slice(),
            none.as_slice(),
            reads,
        ),
        (
            Fault::OneReaderOfAProject,
            none.as_slice(),
            in_a_repository.as_slice(),
            finds,
        ),
    ] {
        assert_eq!(failures(&fixtures_dir(), fault), [], "{fault:?}");
        assert_eq!(failures(&fixtures_version_2_dir(), fault), [], "{fault:?}");
        for (dir, cases) in [
            (shared_cases_dir(), of_version_1),
            (shared_cases_version_2_dir(), of_version_2),
        ] {
            let failed: Vec<(String, Option<usize>, String)> = (cases.iter())
                .map(|(case, step)| ((*case).to_owned(), Some(*step), reason.to_owned()))
                .collect();
            assert_eq!(failures(&dir, fault), failed, "{fault:?}");
        }
    }
}

/// The shared cases of version 1 on the pinned build of release 1, which nothing rebuilds: the build that a second
/// repository installs today answers the read side of shared case 2 and the replay, the fresh run and the retirement
/// of shared case 3. Four files pass, and the delayed search and the hidden record are not served, as the release's
/// own `stale` and hide files are not. The directory holds no file of version 2: that build refuses a Bind that offers
/// version 2 alone with `unsupported_version`, and its seeding mode takes no author, so such a file fails on it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_shared_cases_of_version_1_pass_on_the_pinned_build_but_the_two_it_does_not_serve() {
    use std::os::unix::fs::DirBuilderExt as _;

    use portable_conformance::BuildProvider;

    /// The test's data root, removed at the test's end, also where it fails, behind the provider's own drop.
    struct DataRoot(PathBuf);

    impl Drop for DataRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    let root = std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("the repository's root");
    let data =
        DataRoot(std::env::temp_dir().join(format!("shared-cases-data-{}", std::process::id())));
    (std::fs::DirBuilder::new().mode(0o700))
        .create(&data.0)
        .expect("a data root");
    let mut provider = BuildProvider::from_release(&root, &data.0).expect("the pinned build");
    let unserved = not_served(&mut provider, &shared_cases_dir(), 6);
    provider.stop().expect("the daemon stops");
    let hidden = "shared case 3, a fresh run behind a restriction of the record's class";
    assert_eq!(
        unserved,
        [
            needs(
                "shared case 2, a delayed search",
                DERIVED_SOURCE,
                Operation::Find
            ),
            needs(hidden, CAUTIONED_SOURCE, Operation::Find),
        ]
    );
}
