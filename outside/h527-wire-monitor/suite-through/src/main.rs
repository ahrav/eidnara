//! Runs published case files through a client's program on the conformance suite's own road for a program
//! (`ThroughProgram`), and prints the run's verdict and the cases whose result differs from the run at the interface.
//! After the pattern of seat h461's `suite-run`.
//!
//! `suite-through <scratch dir> <label> <mode> [--env NAME=VALUE]... -- <program> [<argument>...]`
//!
//! Modes: `scripted`, the release set (version 1) on the suite's scripted provider; `scripted-v2`, version 2's case
//! files on the scripted provider that lists every operation and serves a `write`; `release`, the release set on the
//! pinned build of release 1, with a data root of its own inside the scratch directory.

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use portable_conformance::{
    BuildProvider, Case, CaseResult, Launch, Provider, Report, ScriptedProvider, ThroughProgram,
    comparison, fixtures_dir, fixtures_version_2_dir, load_cases, run,
};

const HOST_REVISION: &str = "outside-h527";

fn said(result: &CaseResult) -> String {
    match result {
        CaseResult::Pass => "pass".to_owned(),
        CaseResult::NotServed { .. } => "not served".to_owned(),
        CaseResult::Fail { step, reason } => {
            let reason: String = reason.chars().take(200).collect();
            format!("fail at step {step:?}: {reason}")
        }
    }
}

fn through<P: Provider + Send + 'static>(
    provider: P,
    program: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    pipes: &Path,
    cases: &[portable_conformance::Case],
) -> (Report, usize, P) {
    let mut provider = ThroughProgram::new(provider, program, env, pipes.to_owned());
    let report = run(&mut provider, cases, HOST_REVISION);
    // The form's own list of the steps at which the program wrote what its step's line does not allow.
    let listed = provider.left().len();
    match provider.into_inner() {
        Ok(inner) => (report, listed, inner),
        Err(error) => panic!("the last program ended wrongly: {}", error.0),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let (own, program) = (&args[..split], args.get(split + 1..).unwrap_or_default());
    let (Some(scratch), Some(label), Some(mode), false) =
        (own.first(), own.get(1), own.get(2), program.is_empty())
    else {
        eprintln!(
            "usage: suite-through <scratch dir> <label> <mode> [--env NAME=VALUE]... -- <program> [<argument>...]"
        );
        std::process::exit(2);
    };
    let env: Vec<(OsString, OsString)> = (own.windows(2))
        .filter(|pair| pair[0] == "--env")
        .filter_map(|pair| pair[1].split_once('='))
        .map(|(name, value)| (name.into(), value.into()))
        .collect();
    let program: Vec<OsString> = program.iter().map(OsString::from).collect();
    let scratch = PathBuf::from(scratch);
    let pipes = scratch.join(format!("pipes-{label}-{mode}"));
    let mut private = std::fs::DirBuilder::new();
    private.mode(0o700).recursive(true);
    private
        .create(&pipes)
        .expect("a directory for the named pipes");
    let started = Instant::now();
    let (at_interface, report, listed) = match mode.as_str() {
        "scripted" => {
            let cases = load_cases(&fixtures_dir()).expect("the case files load");
            let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
            let (report, listed, _) =
                through(ScriptedProvider::new(), program, env, &pipes, &cases);
            (direct, report, listed)
        }
        "scripted-v2" => {
            let cases = load_cases(&fixtures_version_2_dir()).expect("the case files load");
            let made = || ScriptedProvider::optional_operations().with_write();
            let direct = run(&mut made(), &cases, HOST_REVISION);
            let (report, listed, _) = through(made(), program, env, &pipes, &cases);
            (direct, report, listed)
        }
        // Version 2's cases on a real build of this checkout, as the daemon crate's own test runs them through `env`:
        // `H527_LAUNCHER` names a launcher that hands `gateway --seed` to the test seeder and every other call to
        // `eidnara-host`, and `H527_PAYLOAD` a development payload. The three files that the tree's test leaves out,
        // for a wait that a program with no client cannot keep, are left out here too.
        "tip-v2" => {
            let dir = fixtures_version_2_dir();
            let left_out = [
                "coverage-of-each-source",
                "end-of-a-binding",
                "end-of-an-alias",
            ]
            .map(|file| {
                let text =
                    std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
                let case: Case = serde_json::from_str(&text).expect("a case");
                case.name
            });
            let mut cases = load_cases(&dir).expect("the case files load");
            cases.retain(|case| !left_out.contains(&case.name));
            let named =
                |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is set"));
            let launch = || Launch {
                launcher: named("H527_LAUNCHER").into(),
                start_args: vec!["--payload-dir".into(), named("H527_PAYLOAD").into()],
                env: vec![
                    ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                    ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ],
            };
            let data = |name: &str| {
                let data = scratch.join(format!("d-{label}-{name}"));
                private.create(&data).expect("a data root");
                data
            };
            let (first, second) = (data("a"), data("b"));
            let mut direct = BuildProvider::new(launch(), &first).expect("the build");
            let at_interface = run(&mut direct, &cases, HOST_REVISION);
            direct.stop().expect("the daemon stops");
            drop(direct);
            let inner = BuildProvider::new(launch(), &second).expect("the build");
            let (report, listed, mut inner) = through(inner, program, env, &pipes, &cases);
            inner.stop().expect("the daemon stops");
            drop(inner);
            let _ = std::fs::remove_dir_all(&first);
            let _ = std::fs::remove_dir_all(&second);
            (at_interface, report, listed)
        }
        "release" => {
            let cases = load_cases(&fixtures_dir()).expect("the case files load");
            let repository = fixtures_dir()
                .ancestors()
                .nth(3)
                .expect("the checkout")
                .to_path_buf();
            let data = |name: &str| {
                let data = scratch.join(format!("d-{label}-{name}"));
                private.create(&data).expect("a data root");
                data
            };
            let (first, second) = (data("a"), data("b"));
            let mut direct =
                BuildProvider::from_release(&repository, &first).expect("the pinned build");
            let at_interface = run(&mut direct, &cases, HOST_REVISION);
            direct.stop().expect("the daemon stops");
            drop(direct);
            let inner =
                BuildProvider::from_release(&repository, &second).expect("the pinned build");
            let (report, listed, mut inner) = through(inner, program, env, &pipes, &cases);
            inner.stop().expect("the daemon stops");
            drop(inner);
            let _ = std::fs::remove_dir_all(&first);
            let _ = std::fs::remove_dir_all(&second);
            (at_interface, report, listed)
        }
        _ => {
            eprintln!("suite-through: the mode is scripted, scripted-v2, release or tip-v2");
            std::process::exit(2);
        }
    };
    let _ = std::fs::remove_dir_all(&pipes);
    let differ = comparison(&at_interface, &report);
    let count = |report: &Report, want: fn(&CaseResult) -> bool| {
        report
            .cases
            .iter()
            .filter(|case| want(&case.result))
            .count()
    };
    let row = |name: &str, report: &Report| {
        format!(
            "{name}: run passed {}, pass {}, fail {}, not served {}",
            report.passed,
            count(report, |result| matches!(result, CaseResult::Pass)),
            count(report, |result| matches!(result, CaseResult::Fail { .. })),
            count(report, |result| matches!(
                result,
                CaseResult::NotServed { .. }
            )),
        )
    };
    println!(
        "{label}\t{mode}\tcases {}\t{}\t{}\tcases that differ {}\tsteps the form lists {listed}\t{:.1} s",
        report.cases.len(),
        row("at the interface", &at_interface),
        row("through the program", &report),
        differ.len(),
        started.elapsed().as_secs_f64()
    );
    for (direct, through) in at_interface.cases.iter().zip(&report.cases) {
        if differ.contains(&through.name) {
            println!(
                "    {}: {} at the interface, {} through the program",
                through.name,
                said(&direct.result),
                said(&through.result)
            );
        }
    }
}
