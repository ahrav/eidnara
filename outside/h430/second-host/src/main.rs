// Outside seat h430: the runner of a second host's developer. It runs a directory of case files on one provider of the
// conformance crate, at the interface or through a client program, and prints the report as JSON.
//
// runner <provider> <case directory> <data root> [program and its arguments]
//
// The providers: `scripted` (version 1), `scripted-v2`, `scripted-write`, `pinned` (release 1's pinned build), `tip`
// (the build that the README's Install block makes in this checkout, started as the README starts a build), `dev`
// (this checkout's debug `eidnara-host` with a development payload, as the daemon crate's own tests start one), and
// the prototype of two data roots behind one interface, `two-scripted`, `two-dev` and `two-pinned` (two_roots.rs),
// whose second root stands beside the first as `<data root>-2`.
mod two_roots;

use portable_conformance::{BuildProvider, Launch, Provider, ScriptedProvider, ThroughProgram, run_dir};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use two_roots::TwoRoots;

/// The checkout that this package stands in, three directories above its manifest.
fn checkout() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::canonicalize(manifest.join("../../..")).expect("the checkout above outside/h430/second-host")
}

fn report(provider: &mut dyn Provider, dir: &Path) -> i32 {
    match run_dir(provider, dir, "outside-h430-second-host") {
        Ok(report) => {
            println!("{}", serde_json::to_string_pretty(&report).expect("the report as JSON"));
            if report.passed { 0 } else { 1 }
        }
        Err(refused) => {
            println!("CASE FILES REFUSED: {refused}");
            2
        }
    }
}

fn build(kind: &str, data: &Path) -> BuildProvider {
    match kind {
        "pinned" => BuildProvider::from_release(&checkout(), data).expect("the pinned build"),
        "dev" => {
            let payload = data.parent().expect("a parent").join("payload");
            let launch = Launch {
                launcher: checkout().join("target/debug/eidnara-host"),
                start_args: vec!["--payload-dir".into(), payload.into_os_string()],
                env: vec![
                    ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                    ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ],
            };
            BuildProvider::new(launch, data).expect("the build of this checkout")
        }
        "tip" => {
            // The build that the README's Install block makes in the checkout: its payload directory and the digest
            // of its manifest, as the first block of the section "The contract release's pinned build" computes one.
            let dir = checkout().join("packages/host-linux-x64-gnu");
            let digest = std::env::var("H430_TIP_DIGEST").expect("the digest of the tip's payload manifest");
            let launch = Launch {
                launcher: dir.join("payload/bin/eidnara-host"),
                start_args: vec![
                    "--payload-dir".into(),
                    dir.into_os_string(),
                    "--payload-manifest-digest".into(),
                    digest.into(),
                ],
                env: Vec::new(),
            };
            BuildProvider::new(launch, data).expect("the installed build of this checkout")
        }
        other => panic!("no build named {other}"),
    }
}

fn second_root(data: &Path) -> PathBuf {
    let mut name = data.file_name().expect("a name").to_owned();
    name.push("-2");
    let second = data.with_file_name(name);
    std::fs::DirBuilder::new().mode(0o700).create(&second).expect("the second data root");
    second
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (kind, dir, data) = (args[1].as_str(), Path::new(&args[2]), PathBuf::from(&args[3]));
    let program: Vec<std::ffi::OsString> = args[4..].iter().map(Into::into).collect();
    let status = match kind {
        "scripted" | "scripted-v2" | "scripted-write" => {
            let mut provider = match kind {
                "scripted" => ScriptedProvider::new(),
                "scripted-v2" => ScriptedProvider::both_versions(),
                _ => ScriptedProvider::optional_operations().with_write(),
            };
            if program.is_empty() {
                report(&mut provider, dir)
            } else {
                let mut through = ThroughProgram::new(provider, program, Vec::new(), data.clone());
                let status = report(&mut through, dir);
                through.into_inner().expect("each program ends");
                status
            }
        }
        "two-scripted" => {
            let mut provider = TwoRoots::new(ScriptedProvider::both_versions(), ScriptedProvider::both_versions(), false);
            report(&mut provider, dir)
        }
        "two-dev" | "two-pinned" | "two-dev-marked" | "two-pinned-marked" | "two-tip-marked" => {
            let marked = kind.ends_with("-marked");
            let of = kind[4..].trim_end_matches("-marked");
            let second = second_root(&data);
            let mut provider = TwoRoots::new(build(of, &data), build(of, &second), marked);
            let status = report(&mut provider, dir);
            eprintln!("pairs of the first root: {:?}", provider.pairs[0]);
            eprintln!("pairs of the second root: {:?}", provider.pairs[1]);
            provider.first.stop().expect("the first daemon stops");
            provider.second.stop().expect("the second daemon stops");
            status
        }
        _ => {
            let provider = build(kind, &data);
            if program.is_empty() {
                let mut provider = provider;
                let status = report(&mut provider, dir);
                provider.stop().expect("the daemon stops");
                status
            } else {
                let pipes = data.parent().expect("a parent").join("pipes");
                std::fs::create_dir_all(&pipes).expect("a directory for the pipes");
                let mut through = ThroughProgram::new(provider, program, Vec::new(), pipes);
                let status = report(&mut through, dir);
                let mut provider = through.into_inner().expect("each program ends");
                provider.stop().expect("the daemon stops");
                status
            }
        }
    };
    std::process::exit(status);
}
