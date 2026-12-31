//! Runs the published case files of version 1 through a client program, as the README's block for a client that is
//! a program does, and prints the cases whose result differs from the run at the interface.
//!
//! `suite-run <scratch dir> <label> <mode> [--env NAME=VALUE]... -- <program> [<argument>...]`
//!
//! Modes: `scripted-plain`, the release set on the suite's scripted provider with each answer line as sent;
//! `scripted-varied`, the same behind far ends that write each line under every `Variation`, or under those that
//! `H461_VARY` names; `release`, the release
//! set on the pinned build of release 1 (`BuildProvider::from_release`), with a data root of its own inside the scratch
//! directory, which the run removes once the daemon is stopped; `release-varied`, the same behind varied far ends;
//! `release-place`, the program in a gateway's place on the pinned build behind a launcher, as the README gives it.

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use portable_conformance::{
    BuildProvider, CaseResult, Launch, Report, ScriptedProvider, ThroughProgram, Variation,
    fixtures_dir, load_cases, run,
};

const HOST_REVISION: &str = "outside-h461";

fn failed(report: &Report) -> Vec<String> {
    (report.cases.iter())
        .filter_map(|case| match &case.result {
            CaseResult::Fail { step, reason } => {
                let reason: String = reason.chars().take(200).collect();
                Some(format!("{} (step {step:?}): {reason}", case.name))
            }
            CaseResult::Pass | CaseResult::NotServed { .. } => None,
        })
        .collect()
}

fn differing(at_interface: &Report, through: &Report) -> Vec<String> {
    (at_interface.cases.iter().zip(&through.cases))
        .filter(|(direct, through)| direct.result != through.result)
        .map(|(direct, through)| {
            let said = |result: &CaseResult| match result {
                CaseResult::Pass => "pass".to_owned(),
                CaseResult::NotServed { .. } => "not served".to_owned(),
                CaseResult::Fail { step, reason } => {
                    let reason: String = reason.chars().take(160).collect();
                    format!("fail at step {step:?}: {reason}")
                }
            };
            format!(
                "{}: {} at the interface, {} through the program",
                direct.name,
                said(&direct.result),
                said(&through.result)
            )
        })
        .collect()
}

/// The variations of a varied road: every one, or those that `H461_VARY` names, as `Entries,Unfit`.
fn chosen() -> Vec<Variation> {
    let Ok(names) = std::env::var("H461_VARY") else {
        return Variation::ALL.to_vec();
    };
    (Variation::ALL.iter())
        .copied()
        .filter(|one| names.split(',').any(|name| name == format!("{one:?}")))
        .collect()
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
            "usage: suite-run <scratch dir> <label> <mode> [--env NAME=VALUE]... -- <program> [<argument>...]"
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
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let started = Instant::now();
    let (through, differ) = match mode.as_str() {
        "scripted-plain" | "scripted-varied" => {
            let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
            assert!(at_interface.passed, "the run at the interface passes");
            let provider =
                ThroughProgram::new(ScriptedProvider::new(), program, env, pipes.clone());
            let chosen = chosen();
            let vary: &[Variation] = if mode == "scripted-varied" {
                &chosen
            } else {
                &[]
            };
            let mut provider = provider.varied(vary);
            let through = run(&mut provider, &cases, HOST_REVISION);
            let ended = provider.into_inner().map(drop);
            if let Err(error) = ended {
                println!(
                    "{label}\t{mode}\tthe last program ended wrongly: {}",
                    error.0
                );
            }
            let differ = differing(&at_interface, &through);
            (through, differ)
        }
        "release" | "release-varied" => {
            let data = scratch.join(format!("d-{label}"));
            private.create(&data).expect("a data root");
            let repository = repository();
            let direct = BuildProvider::from_release(&repository, &data).expect("the pinned build");
            let vary: &[Variation] = if mode == "release-varied" {
                Variation::ALL
            } else {
                &[]
            };
            let mut provider =
                ThroughProgram::new(direct, program, env, pipes.clone()).varied(vary);
            let through = run(&mut provider, &cases, HOST_REVISION);
            match provider.into_inner() {
                Ok(mut direct) => direct.stop().expect("the daemon stops"),
                Err(error) => println!(
                    "{label}\t{mode}\tthe last program ended wrongly: {}",
                    error.0
                ),
            }
            let _ = std::fs::remove_dir_all(&data);
            let failed = failed(&through);
            (through, failed)
        }
        // The program in a gateway's place on the pinned build, behind a launcher as the README's paragraph gives it:
        // a `gateway` call without `--seed` runs through the program, and every other call goes to the build's own
        // launcher. `H461_PINNED_HOST` names that launcher in a build unpacked as the README's first block unpacks it,
        // `H461_PINNED_PAYLOAD` its payload directory and `H461_PINNED_DIGEST` the payload manifest's digest.
        "release-place" => {
            use std::os::unix::fs::OpenOptionsExt as _;
            let pinned =
                |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is set"));
            let host = pinned("H461_PINNED_HOST");
            let quoted = |word: &OsString| format!("'{}'", word.to_string_lossy());
            let words: Vec<String> = program.iter().map(quoted).collect();
            let script = format!(
                "#!/bin/sh\nif [ \"$1\" = gateway ] && [ \"$2\" != --seed ]; then\n  exec {} '{host}' \"$@\"\nfi\nexec '{host}' \"$@\"\n",
                words.join(" ")
            );
            let launcher = pipes.join("launcher");
            let mut file = std::fs::OpenOptions::new();
            let file = file
                .write(true)
                .create_new(true)
                .mode(0o700)
                .open(&launcher);
            std::io::Write::write_all(&mut file.expect("a new launcher"), script.as_bytes())
                .expect("the launcher's text");
            let data = scratch.join(format!("d-{label}"));
            private.create(&data).expect("a data root");
            let mut env = env;
            env.push(("PATH".into(), std::env::var_os("PATH").unwrap_or_default()));
            let launch = Launch {
                launcher,
                start_args: vec![
                    "--payload-dir".into(),
                    pinned("H461_PINNED_PAYLOAD").into(),
                    "--payload-manifest-digest".into(),
                    pinned("H461_PINNED_DIGEST").into(),
                ],
                env,
            };
            let mut provider = BuildProvider::new(launch, &data).expect("the launcher");
            let through = run(&mut provider, &cases, HOST_REVISION);
            if let Err(error) = provider.stop() {
                println!("{label}\t{mode}\tthe daemon did not stop: {}", error.0);
            }
            drop(provider);
            let _ = std::fs::remove_dir_all(&data);
            let failed = failed(&through);
            (through, failed)
        }
        _ => {
            eprintln!(
                "suite-run: the mode is scripted-plain, scripted-varied, release, release-varied or release-place"
            );
            std::process::exit(2);
        }
    };
    let _ = std::fs::remove_dir_all(&pipes);
    let count = |want: fn(&CaseResult) -> bool| {
        through
            .cases
            .iter()
            .filter(|case| want(&case.result))
            .count()
    };
    println!(
        "{label}\t{mode}\trun passed: {}\tcases {}: pass {}, fail {}, not served {}\tdiffer or fail: {}\t{:.1} s",
        through.passed,
        through.cases.len(),
        count(|result| matches!(result, CaseResult::Pass)),
        count(|result| matches!(result, CaseResult::Fail { .. })),
        count(|result| matches!(result, CaseResult::NotServed { .. })),
        differ.len(),
        started.elapsed().as_secs_f64()
    );
    for line in differ {
        println!("    {line}");
    }
}

/// The checkout that holds the pinned build: four directories above the suite's case files.
fn repository() -> PathBuf {
    let fixtures = fixtures_dir();
    Path::new(&fixtures)
        .ancestors()
        .nth(3)
        .expect("the checkout above the crate")
        .to_path_buf()
}
