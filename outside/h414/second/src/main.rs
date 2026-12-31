//! Outside seat h414: one joint run of a second repository. It runs a case directory of the conformance crate on one
//! provider, at the interface or through a client's program, and writes the run's report as JSON, the result to keep.
//!
//! `second <release|version-2> <scripted|scripted-both|scripted-write|pinned|tip> <interface|program> <out.json> [program word...]`
//!
//! The environment names the rest: `H414_HOST_REVISION`, the string the report takes as the host's revision;
//! `H414_DATA`, a data root for a real build; `H414_REPOSITORY`, the checkout that holds the pinned build;
//! `H414_LAUNCHER` and `H414_PAYLOAD`, a launcher and a payload directory of a build of the tip; `H414_PIPES`, a
//! directory for the program's named pipes.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Instant;

use portable_conformance::{
    BuildProvider, Launch, Provider, Report, ScriptedProvider, ThroughProgram, Variation, fixtures_dir,
    fixtures_version_2_dir, run_dir,
};

fn named(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is not set"))
}

/// What a provider owes at the run's end.
trait Ended {
    fn ended(&mut self) -> Result<(), String>;
}

impl Ended for ScriptedProvider {
    fn ended(&mut self) -> Result<(), String> {
        Ok(())
    }
}

impl Ended for BuildProvider {
    fn ended(&mut self) -> Result<(), String> {
        self.stop().map_err(|failure| failure.0)
    }
}

fn joint<P: Provider + Ended + Send + 'static>(
    mut provider: P,
    directory: &Path,
    program: Vec<OsString>,
    host: &str,
) -> Option<Report> {
    let report = if program.is_empty() {
        let report = run_dir(&mut provider, directory, host);
        if let Err(failure) = provider.ended() {
            eprintln!("second: the provider's end: {failure}");
        }
        report
    } else {
        let pipes = PathBuf::from(named("H414_PIPES"));
        let mut through = ThroughProgram::new(provider, program, Vec::new(), pipes).varied(&varied());
        let report = run_dir(&mut through, directory, host);
        match through.into_inner() {
            Ok(mut provider) => {
                if let Err(failure) = provider.ended() {
                    eprintln!("second: the provider's end: {failure}");
                }
            }
            Err(failure) => eprintln!("second: the program's end: {}", failure.0),
        }
        report
    };
    match report {
        Ok(report) => Some(report),
        Err(failure) => {
            eprintln!("second: the case directory: {failure:?}");
            None
        }
    }
}

fn main() {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let word = |at: usize| args[at].to_str().expect("a word").to_owned();
    let (directory, provider, road, out) = (word(0), word(1), word(2), PathBuf::from(&args[3]));
    let program = match road.as_str() {
        "interface" => Vec::new(),
        "program" | "program-varied" => args[4..].to_vec(),
        other => panic!("no road {other}"),
    };
    let directory = match directory.as_str() {
        "release" => fixtures_dir(),
        "version-2" => fixtures_version_2_dir(),
        other if other.starts_with('/') => PathBuf::from(other),
        other => panic!("no directory {other}"),
    };
    let host = named("H414_HOST_REVISION");
    let started = Instant::now();
    let report = match provider.as_str() {
        "scripted" => joint(ScriptedProvider::new(), &directory, program, &host),
        "scripted-both" => joint(ScriptedProvider::both_versions(), &directory, program, &host),
        "scripted-write" => {
            let provider = ScriptedProvider::optional_operations().with_write();
            joint(provider, &directory, program, &host)
        }
        "pinned" => {
            let (repository, data) = (named("H414_REPOSITORY"), named("H414_DATA"));
            let provider = BuildProvider::from_release(Path::new(&repository), Path::new(&data));
            joint(provider.expect("the pinned build"), &directory, program, &host)
        }
        "tip" => {
            let launch = Launch {
                launcher: PathBuf::from(named("H414_LAUNCHER")),
                start_args: vec!["--payload-dir".into(), named("H414_PAYLOAD").into()],
                env: vec![
                    ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                    ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ],
            };
            let provider = BuildProvider::new(launch, Path::new(&named("H414_DATA")));
            joint(provider.expect("the build of the tip"), &directory, program, &host)
        }
        "launch" => {
            // A launcher of the caller's own, with what follows `start` in the README's first block, a word a line.
            let start_args = named("H414_START_ARGS").lines().map(OsString::from).collect();
            let launch = Launch { launcher: PathBuf::from(named("H414_LAUNCHER")), start_args, env: Vec::new() };
            let provider = BuildProvider::new(launch, Path::new(&named("H414_DATA")));
            joint(provider.expect("the build behind the launcher"), &directory, program, &host)
        }
        other => panic!("no provider {other}"),
    };
    let seconds = started.elapsed().as_secs_f64();
    let Some(report) = report else {
        std::process::exit(3);
    };
    let text = serde_json::to_string_pretty(&report).expect("the report as JSON");
    std::fs::write(&out, text + "\n").expect("the report's file");
    let value = serde_json::to_value(&report).expect("the report as a value");
    let count = |word: &str| {
        let cases = value["cases"].as_array().expect("the cases");
        cases.iter().filter(|case| case["result"] == word).count()
    };
    println!(
        "passed={} cases={} pass={} fail={} not_served={} listed_but_not_served={} contract_version={} bound_versions={:?} build={} host_revision={} seconds={seconds:.1}",
        report.passed, report.cases.len(), count("pass"), count("fail"), count("not_served"),
        report.listed_but_not_served.len(), report.contract_version, report.bound_versions, report.build,
        report.host_revision,
    );
}

/// The variations of the answer lines that `H414_VARY` names, by their names with commas between, `all` for every one;
/// none where it is not set.
fn varied() -> Vec<Variation> {
    let Ok(named) = env::var("H414_VARY") else {
        return Vec::new();
    };
    let one = |word: &str| match word {
        "order" => Variation::Order,
        "space" => Variation::Space,
        "escapes" => Variation::Escapes,
        "members" => Variation::Members,
        "words" => Variation::Words,
        "entries" => Variation::Entries,
        "discarded" => Variation::Discarded,
        "unreadable" => Variation::Unreadable,
        "out-of-bounds" => Variation::OutOfBounds,
        "unfit" => Variation::Unfit,
        other => panic!("no variation {other}"),
    };
    match named.as_str() {
        "all" => Variation::ALL.to_vec(),
        named => named.split(',').map(one).collect(),
    }
}
