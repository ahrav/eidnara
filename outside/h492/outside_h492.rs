//! Outside seat h492 (use, ergonomics; O2.4): the conformance suite's case files through a host's program, as the
//! README's `ThroughProgram` road gives it, on a real build of this checkout (the daemon crate's own `eidnara-host`
//! with a development payload, as `portable_build.rs` starts one) or on the suite's scripted provider.
//!
//! `H492_PROGRAM` is the program and its own arguments as a JSON list of strings; without it the run is at the
//! interface, with no program. `H492_ENV` is a JSON object of strings added to the program's environment.
//! `H492_PROVIDER` is `build` (the default), `scripted` or `release` (the pinned build of release 1, as the README's
//! block takes it). `H492_SET` is `2` (the default), `1` or a path of a
//! directory of case files. `H492_OUT` names the file that takes the report as JSON.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/data_files.rs"]
mod data_files;
#[allow(dead_code)]
#[path = "support/data_root.rs"]
mod data_root;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::PathBuf;
use std::time::Instant;

use gateway_process::{private_dir, seeding_launcher};
use portable_conformance::{
    BuildProvider, CaseResult, Launch, Provider, Report, ScriptedProvider, ThroughProgram,
    fixtures_dir, fixtures_version_2_dir, run_dir,
};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

fn set() -> PathBuf {
    match std::env::var("H492_SET").as_deref() {
        Ok("1") => fixtures_dir(),
        Ok("2") | Err(_) => fixtures_version_2_dir(),
        Ok(path) => PathBuf::from(path),
    }
}

fn program() -> Option<(Vec<OsString>, Vec<(OsString, OsString)>)> {
    let program = std::env::var("H492_PROGRAM").ok()?;
    let program: Vec<String> = serde_json::from_str(&program).expect("H492_PROGRAM is a JSON list");
    let env = std::env::var("H492_ENV").unwrap_or_else(|_| "{}".to_owned());
    let env: std::collections::BTreeMap<String, String> =
        serde_json::from_str(&env).expect("H492_ENV is a JSON object");
    Some((
        program.into_iter().map(OsString::from).collect(),
        env.into_iter().map(|(name, value)| (name.into(), value.into())).collect(),
    ))
}

/// Runs the set on `provider`, through the program where one is named, and hands the provider back.
fn through<P: Provider + Send + 'static>(provider: P, pipes: PathBuf) -> (Report, P) {
    let label = std::env::var("H492_LABEL").unwrap_or_else(|_| "h492".to_owned());
    match program() {
        None => {
            let mut provider = provider;
            let report = run_dir(&mut provider, &set(), &label).expect("the cases load");
            (report, provider)
        }
        Some((program, env)) => {
            let mut road = ThroughProgram::new(provider, program, env, pipes);
            let report = run_dir(&mut road, &set(), &label).expect("the cases load");
            let provider = match road.into_inner() {
                Ok(provider) => provider,
                Err(failure) => panic!("the program's last end: {failure:?}"),
            };
            (report, provider)
        }
    }
}

#[test]
fn the_set_through_the_program() {
    let scratch = private_dir();
    let began = Instant::now();
    let report = if std::env::var("H492_PROVIDER").as_deref() == Ok("scripted") {
        let provider = ScriptedProvider::optional_operations().with_write();
        through(provider, scratch.path().to_owned()).0
    } else if std::env::var("H492_PROVIDER").as_deref() == Ok("release") {
        // The README's block for a client that is a program: the pinned build of release 1 out of the checkout, and
        // the data root as the directory of the named pipes.
        let data = scratch.path().join("data");
        std::fs::DirBuilder::new().mode(0o700).create(&data).expect("the data root");
        let fixtures = fixtures_dir();
        let repository = fixtures.ancestors().nth(3).expect("the checkout");
        let provider = BuildProvider::from_release(repository, &data).expect("the pinned build");
        let (report, mut provider) = through(provider, data.clone());
        if let Err(failure) = provider.stop() {
            println!("h492: the provider's stop: {failure:?}");
        }
        report
    } else {
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), "#dev-binary-bytes").expect("the payload's tool");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        let data = scratch.path().join("data");
        std::fs::DirBuilder::new().mode(0o700).create(&data).expect("the data root");
        let launch = Launch {
            launcher: seeding_launcher(scratch.path()),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        };
        let mut provider = BuildProvider::new(launch, &data).expect("the provider");
        provider.name_program(std::path::Path::new(BIN)).expect("the binary");
        let (report, mut provider) = through(provider, scratch.path().to_owned());
        if let Err(failure) = provider.stop() {
            println!("h492: the provider's stop: {failure:?}");
        }
        report
    };
    let took = began.elapsed();
    let (mut passed, mut failed, mut not_served) = (0, 0, 0);
    for case in &report.cases {
        match &case.result {
            CaseResult::Pass => passed += 1,
            CaseResult::Fail { step, reason } => {
                failed += 1;
                println!("h492-fail\t{}\tstep {step:?}\t{reason}", case.name);
            }
            CaseResult::NotServed { .. } => not_served += 1,
        }
    }
    println!(
        "h492-counts\tcases={}\tpassed={passed}\tfailed={failed}\tnot_served={not_served}\treport.passed={}\tseconds={:.1}",
        report.cases.len(),
        report.passed,
        took.as_secs_f64()
    );
    if let Ok(out) = std::env::var("H492_OUT") {
        let text = serde_json::to_string_pretty(&report).expect("the report encodes");
        std::fs::write(out, text).expect("the report is written");
    }
}
