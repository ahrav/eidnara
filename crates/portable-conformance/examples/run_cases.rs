//! Runs a directory of case files against a build of the product and prints the report as JSON: at the provider
//! interface, or through a client that is a program, in any language, which [`ThroughProgram`] starts.
//!
//! `run_cases [--varied] [--revision <text>] <build directory> <case directory> [<program> [<argument>...]]`
//!
//! The build directory is an unpacked build, the pinned build's `build` or a release package's `package`: it holds
//! `payload-manifest.json` and `payload/bin/eidnara-host`. The run starts a daemon of that build under a data root of
//! its own in the temporary directory, `run-cases-<process id>-<number>`, stops it at its end and removes the root
//! once the daemon is stopped; a root that stays is named on standard error. A data root holds at most 84 bytes.
//!
//! With a program, each case runs through it, and the named pipes stand in the data root. `--varied` has the far
//! end write each answer as [`Variation::ALL`] varies it: the run without it holds a program to the answers of this
//! build, and the run with it to the lines that a later build may write and to lines that the contract has a client
//! discard. Neither holds a program to the version it takes, to the request ids it sends or to its own `unavailable`
//! at a deadline. `--revision` is the report's `host_revision`, the commit or the release of the client that ran.
//!
//! The example exits with 0 where the report's `passed` is true, 1 where it is false, 2 for a usage error, and 3
//! where no report was made: the build did not start, or a case file was refused.

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use portable_conformance::{
    BuildProvider, Launch, ProviderError, Report, ThroughProgram, Variation, run_dir,
};
use sha2::{Digest, Sha256};

const USAGE: &str = "usage: run_cases [--varied] [--revision <text>] <build directory> <case directory> [<program> [<argument>...]]";

struct Run {
    varied: bool,
    revision: String,
    build: PathBuf,
    cases: PathBuf,
    program: Vec<OsString>,
}

fn arguments() -> Option<Run> {
    let mut args = std::env::args_os().skip(1).peekable();
    let (mut varied, mut revision) = (false, String::from("unnamed"));
    loop {
        match args.peek().and_then(|word| word.to_str()) {
            Some("--varied") => varied = args.next().is_some(),
            Some("--revision") => revision = args.nth(1)?.into_string().ok()?,
            _ => break,
        }
    }
    let (build, cases) = (args.next()?.into(), args.next()?.into());
    let program: Vec<OsString> = args.collect();
    (!varied || !program.is_empty()).then_some(Run {
        varied,
        revision,
        build,
        cases,
        program,
    })
}

/// The digest that `start` takes with the payload directory: the SHA-256 of the manifest without one trailing newline.
fn manifest_digest(build: &Path) -> Result<String, String> {
    let manifest = build.join("payload-manifest.json");
    let bytes =
        std::fs::read(&manifest).map_err(|cause| format!("{}: {cause}", manifest.display()))?;
    Ok(format!(
        "{:x}",
        Sha256::digest(bytes.strip_suffix(b"\n").unwrap_or(&bytes))
    ))
}

fn report(run: Run) -> Result<Report, String> {
    let digest = manifest_digest(&run.build)?;
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("run-cases-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .ok_or("no data root could be made in the temporary directory")?;
    let launch = Launch {
        launcher: run.build.join("payload/bin/eidnara-host"),
        start_args: vec![
            "--payload-dir".into(),
            run.build.clone().into(),
            "--payload-manifest-digest".into(),
            digest.into(),
        ],
        env: Vec::new(),
    };
    let text = |ProviderError(failure)| failure;
    let mut provider = BuildProvider::new(launch, &data).map_err(|failure| {
        drop(std::fs::remove_dir(&data));
        text(failure)
    })?;
    let (report, provider) = if run.program.is_empty() {
        (
            run_dir(&mut provider, &run.cases, &run.revision),
            Ok(provider),
        )
    } else {
        let mut through = ThroughProgram::new(provider, run.program, Vec::new(), data.clone());
        if run.varied {
            through = through.varied(Variation::ALL);
        }
        let report = run_dir(&mut through, &run.cases, &run.revision);
        (report, through.into_inner())
    };
    match provider.and_then(|mut provider| provider.stop()) {
        Ok(()) => drop(std::fs::remove_dir_all(&data)),
        Err(failure) => eprintln!(
            "run_cases: the data root {} stays: {failure}",
            data.display()
        ),
    }
    report.map_err(|refused| refused.to_string())
}

fn main() -> ExitCode {
    let Some(run) = arguments() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match report(run) {
        Ok(report) => {
            let json = serde_json::to_string_pretty(&report).expect("a report is JSON");
            println!("{json}");
            ExitCode::from(u8::from(!report.passed))
        }
        Err(failure) => {
            eprintln!("run_cases: {failure}");
            ExitCode::from(3)
        }
    }
}
