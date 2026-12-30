// The harness of the second repository: one run of a directory of case files against one provider,
// at the interface or through this host's program, written out as the suite's own report.
// Each choice comes from the environment so that one built test serves every run of the table.
use portable_conformance::{
    BuildProvider, Provider, Report, ScriptedProvider, ThroughProgram, Variation, fixtures_dir,
    fixtures_version_2_dir, run_dir,
};
#[path = "support/recording.rs"]
mod recording;
#[path = "support/through_host.rs"]
mod through_host;

use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"))
}

/// What the last run's provider saw of its Binds, for the joint record.
static SEEN: std::sync::Mutex<Option<(std::collections::BTreeMap<u32, u64>, u64)>> = std::sync::Mutex::new(None);

/// Runs `dir` on `provider` by the road the environment names, with a recorder next to the provider, and hands the
/// provider back for its stop.
fn one_run<P: Provider + Send + 'static>(
    provider: P,
    dir: &Path,
    revision: &str,
    pipes: &Path,
) -> (Result<Report, String>, P) {
    let (recording, seen) = recording::Recording::new(provider);
    let (report, recording) = routed(recording, dir, revision, pipes);
    let seen = seen.lock().unwrap();
    *SEEN.lock().unwrap() = Some((seen.bound.clone(), seen.refused));
    (report, recording.inner)
}

/// Runs `dir` on `provider`, through the program where one is named, and hands the provider back.
fn routed<P: Provider + Send + 'static>(
    provider: P,
    dir: &Path,
    revision: &str,
    pipes: &Path,
) -> (Result<Report, String>, P) {
    match std::env::var("H325_PROGRAM") {
        Ok(program) if !program.is_empty() => {
            let program: Vec<OsString> = program.split('\n').map(OsString::from).collect();
            if std::env::var("H325_FORM").as_deref() == Ok("host") {
                // The seat's own form, which carries version 2: see tests/support/through_host.rs.
                let mut through = through_host::ThroughHost::new(provider, program, pipes.to_path_buf());
                let report = run_dir(&mut through, dir, revision).map_err(|e| format!("{e:?}"));
                return (report, through.into_inner());
            }
            let mut through = ThroughProgram::new(provider, program, Vec::new(), pipes.to_path_buf())
                .varied(&variations());
            let report = run_dir(&mut through, dir, revision).map_err(|e| format!("{e:?}"));
            let provider = through.into_inner().expect("the program ends as a gateway ends");
            (report, provider)
        }
        _ => {
            let mut provider = provider;
            let report = run_dir(&mut provider, dir, revision).map_err(|e| format!("{e:?}"));
            (report, provider)
        }
    }
}

#[test]
fn joint_run() {
    let fixtures = match var("H325_FIXTURES").as_str() {
        "v1" => fixtures_dir(),
        "v2" => fixtures_version_2_dir(),
        other => PathBuf::from(other),
    };
    let revision = var("H325_HOST_REVISION");
    let out = var("H325_OUT");
    let scratch = PathBuf::from(var("H325_SCRATCH"));
    let report = match var("H325_PROVIDER").as_str() {
        "build" => {
            let data = (0..1000)
                .map(|n| scratch.join(format!("d{}-{n}", std::process::id())))
                .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
                .expect("a data root in the scratch directory");
            let repository = fixtures_dir().ancestors().nth(3).unwrap().to_path_buf();
            let config = OsString::from(var("H325_CONFIG"));
            let provider = BuildProvider::from_build_file(
                &repository.join("release/contract-build-linux-x64-gnu.tar.xz.b32"),
                Path::new("build/payload/bin/eidnara-host"),
                Path::new("build"),
                vec![(OsString::from("XDG_CONFIG_HOME"), config)],
                &data,
            )
            .unwrap();
            let (report, mut provider) = one_run(provider, &fixtures, &revision, &data);
            provider.stop().unwrap();
            std::fs::remove_dir_all(&data).unwrap();
            if std::env::var("H325_README_ASSERTS").is_ok() {
                // The two last lines of the README block of the release, word for word, on this run of the pinned build.
                let report = report.clone().unwrap();
                assert!(report.passed, "{:#?}", report.cases);
                assert_eq!(report.not_served.len(), 6, "{:#?}", report.not_served); // a passing report can leave more cases not served
            }
            report
        }
        "launcher" => {
            // This host in the gateway place of the pinned build, behind a launcher of its own.
            let data = (0..1000)
                .map(|n| scratch.join(format!("d{}-{n}", std::process::id())))
                .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
                .expect("a data root in the scratch directory");
            let env = ["XDG_CONFIG_HOME", "PATH", "HOME", "H325_BUILD", "H325_HOST", "H325_ANSWER_LOG", "H325_DISCARD_LOG", "EIDNARA_HOST_TEST_PHASE_CAP_MS", "EIDNARA_HOST_TEST_ALLOW_SELF_EXEC"]
                .iter()
                .filter_map(|name| Some((OsString::from(name), OsString::from(std::env::var(name).ok()?))))
                .collect();
            let launch = portable_conformance::Launch {
                launcher: PathBuf::from(var("H325_LAUNCHER")),
                start_args: var("H325_START_ARGS").split('\n').map(OsString::from).collect(),
                env,
            };
            let provider = BuildProvider::new(launch, &data).unwrap();
            let (report, mut provider) = one_run(provider, &fixtures, &revision, &data);
            provider.stop().unwrap();
            std::fs::remove_dir_all(&data).unwrap();
            report
        }
        scripted => {
            let provider = match scripted {
                "scripted" => ScriptedProvider::new(),
                "scripted-both" => ScriptedProvider::both_versions(),
                "scripted-write" => ScriptedProvider::optional_operations().with_write(),
                other => panic!("unknown provider {other}"),
            };
            let pipes = scratch.join(format!("p{}", std::process::id()));
            std::fs::DirBuilder::new().mode(0o700).create(&pipes).unwrap();
            let (report, _provider) = one_run(provider, &fixtures, &revision, &pipes);
            std::fs::remove_dir_all(&pipes).unwrap();
            report
        }
    };
    let text = match &report {
        Ok(report) => serde_json::to_string_pretty(report).unwrap(),
        Err(refused) => format!("{{\"refused\":{}}}", serde_json::to_string(refused).unwrap()),
    };
    std::fs::write(&out, text + "\n").unwrap();
    // The joint record of the seat: what O4.4 has a joint result name, taken where the suite's report does not hold it.
    if let (Ok(report), Some((bound, refused))) = (&report, SEEN.lock().unwrap().clone()) {
        let said = |name: &str| std::env::var(name).unwrap_or_default();
        let count = |word: &str| report.cases.iter().filter(|case| serde_json::to_value(case).unwrap()["result"] == word).count();
        let joint = serde_json::json!({
            "host_revision": report.host_revision,
            "eidnara_build": { "named_by_the_run": said("H325_BUILD_ID"), "named_by_the_suite": report.build },
            "contract_versions_bound": bound.iter().map(|(version, binds)| serde_json::json!({"version": version, "binds": binds})).collect::<Vec<_>>(),
            "binds_refused": refused,
            "contract_version_in_the_suites_report": report.contract_version,
            "case_set": { "directory": said("H325_CASE_SET"), "files": report.cases.len(), "sha256_of_the_files_in_name_order": said("H325_CASE_SET_SHA"), "suite": said("H325_SUITE") },
            "road": said("H325_ROAD"),
            "provider": said("H325_PROVIDER"),
            "variations": said("H325_VARIED"),
            "passed": report.passed,
            "pass": count("pass"), "fail": count("fail"), "not_served": count("not_served"),
            "report": std::path::Path::new(&out).file_name().unwrap().to_string_lossy(),
        });
        std::fs::write(out.replace(".json", ".joint.json"), serde_json::to_string_pretty(&joint).unwrap() + "\n").unwrap();
    }
}

/// The variations that `H325_VARIED` names, words apart, `all` for every one: how a far end writes each answer line.
fn variations() -> Vec<Variation> {
    let named = std::env::var("H325_VARIED").unwrap_or_default();
    named
        .split_whitespace()
        .flat_map(|name| match name {
            "all" => Variation::ALL.to_vec(),
            "order" => vec![Variation::Order],
            "space" => vec![Variation::Space],
            "escapes" => vec![Variation::Escapes],
            "members" => vec![Variation::Members],
            "words" => vec![Variation::Words],
            "entries" => vec![Variation::Entries],
            "discarded" => vec![Variation::Discarded],
            "unreadable" => vec![Variation::Unreadable],
            "out_of_bounds" => vec![Variation::OutOfBounds],
            "unfit" => vec![Variation::Unfit],
            other => panic!("unknown variation {other}"),
        })
        .collect()
}

/// The host's own walk on the scripted provider: one workspace with one memory, the far end of the seat's form at a
/// pair of named pipes, and the program that `H325_WALK` names, started with the relay as its gateway command.
#[test]
fn walk_on_scripted() {
    use portable_conformance::{Memory, Statement};
    use std::sync::{Arc, Mutex};
    let Ok(walk) = std::env::var("H325_WALK") else { return };
    let scratch = PathBuf::from(var("H325_SCRATCH"));
    let dir = scratch.join(format!("k{}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let mut provider = ScriptedProvider::optional_operations().with_write();
    provider.open(None).unwrap();
    let workspace = Statement::Workspace {
        workspace: "ws-1".into(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&workspace).unwrap();
    let content = portable_contract::MemoryContent {
        category: "FACT".into(),
        summary: "the harbor opens at six".into(),
        rationale: String::new(),
    };
    let memory = Memory { content, writer: "assistant".into(), lineage: "eidnara_memory".into(), author: None, own: false };
    provider.seed(&Statement::Put { workspace: "ws-1".into(), memory }).unwrap();
    let build = provider.build_identity();
    let (requests, answers) = (dir.join("requests"), dir.join("answers"));
    for pipe in [&requests, &answers] {
        assert!(std::process::Command::new("mkfifo").arg(pipe).status().unwrap().success());
    }
    let (inner, failure) = (Arc::new(Mutex::new(provider)), Arc::new(Mutex::new(None)));
    let far = {
        let (inner, failure, requests, answers) = (inner.clone(), failure.clone(), requests.clone(), answers.clone());
        std::thread::spawn(move || through_host::serve(&*inner, "walk", requests, answers, &failure))
    };
    let words: Vec<&str> = walk.split('\n').collect();
    let status = std::process::Command::new(words[0])
        .args(&words[1..])
        .args(["sh", "-c", through_host::RELAY, "sh"])
        .args([&answers, &requests])
        .env("H325_BUILD_NAME", build)
        .status()
        .unwrap();
    far.join().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(status.success(), "{status:?} {:?}", failure.lock().unwrap());
}

/// The contract crate's verdict on each request line of the corpus that `H325_CORPUS` names (a line, a tab, a label):
/// `ok`, or `malformed` with the request id that the line yields. The seat lays it beside its host's own verdicts.
#[test]
fn verdicts() {
    let Ok(corpus) = std::env::var("H325_CORPUS") else { return };
    let text = std::fs::read_to_string(corpus).unwrap();
    let mut out = String::new();
    for row in text.lines() {
        let Some((line, label)) = row.split_once('\t') else { continue };
        let verdict = match portable_contract::decode_request(line.as_bytes()) {
            Ok(_) => "ok".to_owned(),
            Err(refused) => format!("malformed:{}", refused.request_id.as_deref().unwrap_or("-")),
        };
        out += &format!("{verdict}\t{label}\n");
    }
    std::fs::write(var("H325_VERDICTS"), out).unwrap();
}

/// The contract crate's reading of each answer line of the corpus that `H325_ANSWERS` names (a kind, a tab, a line, a
/// tab, a label): `undecodable`, or the answer as the crate serializes it again, its keys sorted.
#[test]
fn answer_verdicts() {
    use portable_contract::{BindAnswer, CaptureAnswer, EndAnswer, FindAnswer, ReachAnswer, ReadAnswer, WriteAnswer, decode_answer};
    fn read<T: portable_contract::Answer + serde::Serialize>(line: &str) -> String {
        match decode_answer::<T>(line.as_bytes()) {
            None => "undecodable".to_owned(),
            Some(answer) => match serde_json::to_value(&answer) {
                Ok(value) => value.to_string(),
                Err(_) => "decodes, and the crate does not serialize it".to_owned(),
            },
        }
    }
    let Ok(corpus) = std::env::var("H325_ANSWERS") else { return };
    let text = std::fs::read_to_string(corpus).unwrap();
    let mut out = String::new();
    for row in text.lines() {
        let mut parts = row.splitn(3, '\t');
        let (Some(kind), Some(line), Some(label)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let verdict = match kind {
            "bind" => read::<BindAnswer>(line),
            "find" => read::<FindAnswer>(line),
            "read" => read::<ReadAnswer>(line),
            "write" => read::<WriteAnswer>(line),
            "reach" => read::<ReachAnswer>(line),
            "end" => read::<EndAnswer>(line),
            "capture" => read::<CaptureAnswer>(line),
            other => panic!("unknown kind {other}"),
        };
        out += &format!("{verdict}\t{kind}\t{label}\n");
    }
    std::fs::write(var("H325_VERDICTS"), out).unwrap();
}
