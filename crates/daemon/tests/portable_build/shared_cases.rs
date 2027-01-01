//! Four shared acceptance cases, 1 (a ranking over the host's own records), 2 (a correction across two harnesses), 3 (a
//! replay beside fresh work) and 4 (recovery and rollback), as far as a
//! case file states the provider's half of each. The test here holds the scripted provider and a real build to each
//! other over those of the files that the runner of the generated lane carries, where a run of a file holds each provider
//! to the file's expectations alone.

use std::path::{Path, PathBuf};

use portable_conformance::{
    Case, CaseResult, Provider as _, Report, ScriptedProvider, Step, StoreState, fixtures_dir,
    fixtures_version_2_dir, load_cases, run_dir,
};
use portable_contract::DEADLINE_MS;

use super::{BIN, Build, sequences};

/// The shared cases of `dir` as the loader reads and checks them, each with its file, in the order of their paths. The
/// loader takes no entry but a case file, so the listing beside it holds the same files where nothing changes the
/// directory between the two.
fn shared_cases(dir: &Path) -> Vec<(PathBuf, Case)> {
    let cases = load_cases(dir).expect("the cases load");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    assert_eq!(files.len(), cases.len());
    (files.into_iter().zip(cases))
        .filter(|(file, _)| {
            let name = file.file_name().expect("a file's name");
            name.as_encoded_bytes().starts_with(b"shared-case-")
        })
        .collect()
}

/// Whether the runner of the generated lane and a real build take each step of the case as it stands but for a valid
/// deadline. The runner sends no erase, delete, `reach`, `end`, `write` or `capture`, refuses a caution and a hide, and
/// leaves out a member
/// that the contract does not define; and the build has no source of derived state to put behind.
fn carried(case: &Case) -> bool {
    let valid = |deadline_ms| (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&deadline_ms);
    case.steps.iter().all(|step| match step {
        Step::Bind(bind) => bind.extra.is_empty(),
        Step::Find(find) => find.extra.is_empty() && valid(find.deadline_ms),
        Step::Read(read) => read.extra.is_empty() && valid(read.deadline_ms),
        Step::Caution(_) | Step::Hide(_) | Step::Reach(_) | Step::End(_) => false,
        Step::Erase(_) | Step::Delete(_) | Step::Write(_) => false,
        Step::Capture(_) | Step::Lapse(_) => false,
        Step::Store(state) => !matches!(state, StoreState::Behind { .. }),
        Step::Workspace(_) | Step::Put(_) | Step::Correct(_) | Step::Retire(_) | Step::Close(_) => {
            true
        }
    })
}

/// Each file that the runner carries is one sequence of it: the two providers answer every step alike, a result's label
/// and a record's provenance among the members compared, and of a Bind's capabilities those of `memory` alone. The files
/// are named here, so that one that the runner no longer carries fails the test. Each deadline is the contract's longest,
/// since the scripted provider holds no request to one but at a paused store, where both providers answer when that
/// deadline has passed. Of the four files of cases 1 and 4 the runner carries the
/// ranking and the timeout with its late reply. It leaves out the two that send a `write` into the pause, the put and the
/// deletion of unknown outcome, since it sends no `write`; a run of the whole directory holds each provider to those.
/// Rejects two providers that each pass a file while one answers
/// another label, in a result or in a record's provenance. The file outside a repository binds two workspaces that map
/// no existing project, so it holds nothing of a mapped directory with no `.git` entry; the real build's provider makes one.
#[test]
fn the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let build = Build::new();
    let mut real = build.provider();
    let mut compared = Vec::new();
    let cases = [fixtures_dir(), fixtures_version_2_dir()].map(|dir| shared_cases(&dir));
    for (seed, (file, mut case)) in (0..).zip(cases.into_iter().flatten()) {
        if !carried(&case) {
            continue;
        }
        for step in &mut case.steps {
            match step {
                Step::Find(find) => find.deadline_ms = DEADLINE_MS.1,
                Step::Read(read) => read.deadline_ms = DEADLINE_MS.1,
                _ => {}
            }
        }
        let sequence = sequences::Sequence {
            scan_bound: case.scan_bound,
            steps: case.steps,
            unmasked: sequences::Unmasked::default(),
        };
        let mut scripted = ScriptedProvider::both_versions()
            .with_capture()
            .with_write();
        if let Err(difference) = sequences::run(seed, &sequence, &mut scripted, &mut real) {
            panic!("{}\n{difference}", case.name);
        }
        compared.push(
            file.file_name()
                .and_then(|name| name.to_str().map(str::to_owned)),
        );
    }
    real.stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let named = [
        "shared-case-2-in-a-repository-shared-record.json",
        "shared-case-2-outside-a-repository.json",
        "shared-case-3-fresh-run-behind-a-retirement.json",
        "shared-case-3-replay-and-fresh-work.json",
        "shared-case-1-ranking-over-host-records.json",
        "shared-case-2-in-a-repository-under-a-scan-bound.json",
        "shared-case-2-in-a-repository.json",
        "shared-case-3-transient-input.json",
        "shared-case-4-timeout-and-late-reply.json",
    ];
    assert_eq!(compared, named.map(|name| Some(name.to_owned())));
}

/// The variables of the joint run: the commit of the checkout in its 40 digits, which each report names as the host's
/// revision, and an existing directory that takes the four reports.
const JOINT_COMMIT: &str = "EIDNARA_JOINT_COMMIT";
const JOINT_REPORTS: &str = "EIDNARA_JOINT_REPORTS";

/// The joint run of both case directories, every shared case among their files: each directory once on the scripted
/// provider in the mode that serves a `write`, `optional_operations().with_write()`, and once on a real build of this
/// checkout, whose provider is told the `eidnara-host` that ran, so that the report names its digest. The reports are
/// written as `<directory>-scripted.json` and `<directory>-real.json`. Each run passes, and the two of a directory name
/// one host revision, contract version, set of bound versions and case set. Run it as
/// `EIDNARA_JOINT_COMMIT=$(git rev-parse HEAD) EIDNARA_JOINT_REPORTS=<directory> cargo test --locked -p daemon --test
/// portable_build -- --ignored both_case_directories`; it prints the path of the `eidnara-host` that ran.
#[test]
#[ignore = "the joint run: set EIDNARA_JOINT_COMMIT and EIDNARA_JOINT_REPORTS and run with --ignored"]
fn both_case_directories_run_on_the_scripted_provider_and_on_a_real_build() {
    let commit = std::env::var(JOINT_COMMIT).expect("the commit of the checkout");
    let is_whole = commit.len() == 40 && commit.bytes().all(|digit| digit.is_ascii_hexdigit());
    assert!(is_whole, "{JOINT_COMMIT} holds the commit's 40 digits");
    let reports = PathBuf::from(std::env::var_os(JOINT_REPORTS).expect("a directory of reports"));
    println!("eidnara-host: {BIN}");
    for dir in [fixtures_dir(), fixtures_version_2_dir()] {
        let name = dir.file_name().and_then(|name| name.to_str());
        let name = name.expect("the directory's name");
        let build = Build::new();
        let mut real = build.provider();
        real.name_program(Path::new(BIN)).expect("the binary");
        let mut scripted = ScriptedProvider::optional_operations().with_write();
        let of_scripted = run_dir(&mut scripted, &dir, &commit).expect("the cases load");
        let of_real = run_dir(&mut real, &dir, &commit).expect("the cases load");
        real.stop()
            .expect("the last case's gateways close and the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
        for (provider, report) in [("scripted", &of_scripted), ("real", &of_real)] {
            let text = serde_json::to_string_pretty(report).expect("the report encodes");
            let written = reports.join(format!("{name}-{provider}.json"));
            std::fs::write(written, text).expect("the report is written");
            let failed = report.cases.iter();
            let failed: Vec<_> = failed
                .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
                .collect();
            assert!(report.passed, "{name}, {provider}: {failed:#?}");
        }
        let names = |report: &Report| {
            let versions = report.bound_versions.clone();
            (report.contract_version, versions, report.case_set.clone())
        };
        assert_eq!(names(&of_scripted), names(&of_real), "{name}");
    }
}

/// The process that the daemon's lifecycle record under `data_root` names, and whether the kernel reports it stopped by
/// a signal: the state is the first field behind the command's closing parenthesis, as in `lifecycle_status_query.rs`.
fn daemon_process(data_root: &Path) -> (u64, bool) {
    let record = std::fs::read(data_root.join("eidnara/run/host-lifecycle.json"));
    let record: serde_json::Value = serde_json::from_slice(&record.expect("the record")).unwrap();
    let pid = record["pid"].as_u64().expect("the daemon's process id");
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    let stopped = stat.rsplit_once(") ");
    (pid, stopped.is_some_and(|(_, rest)| rest.starts_with('T')))
}

/// A run that fails at a paused store leaves no daemon stopped by a signal: the provider's next `open` lets it go and
/// ends it, and starts another for the next case; its `stop` does the same for the last. The pause is real: between the
/// two the kernel reports the daemon stopped. A provider that closed its gateways and ran `stop` on a halted daemon
/// would wait out each bound and leave the process behind.
#[test]
fn a_daemon_that_a_case_left_paused_is_let_go_and_ended() {
    let build = Build::new();
    let mut provider = build.provider();
    let resumed = provider.set_store(&StoreState::Resumed);
    assert!(resumed.is_err(), "a release with nothing paused");
    provider.open(None).expect("the first case opens");
    let paused = provider.set_store(&StoreState::Paused);
    paused.expect("the daemon stops at the signal");
    let (first, is_stopped) = daemon_process(&build.data_root());
    assert!(is_stopped, "the daemon runs on behind a pause");
    provider.open(None).expect("the next case opens");
    let (second, is_stopped) = daemon_process(&build.data_root());
    assert!(
        second != first && !is_stopped,
        "the next case has no daemon of its own"
    );
    assert!(
        !Path::new(&format!("/proc/{first}")).exists(),
        "the paused daemon runs on"
    );
    let paused = provider.set_store(&StoreState::Paused);
    paused.expect("the daemon stops at the signal");
    provider
        .stop()
        .expect("the paused daemon is let go and stopped");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    assert!(
        !Path::new(&format!("/proc/{second}")).exists(),
        "the last daemon runs on"
    );
}
