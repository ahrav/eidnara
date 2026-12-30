//! A kill matrix of the shared acceptance cases: which changes of a case file, and which wrong answers of a provider, the
//! scripted provider's run and a real build's run each notice, and which the lane that holds the two providers to each
//! other notices. A prototype of an outside seat (h335, explore, fields) on a branch of its own. No gate runs it: each
//! test is ignored, and writes its rows as JSON lines under the directory that `SHARED_CASE_MATRIX_OUT` names.
//!
//! `case_mutants_on_both_runners` changes one member, one word, one bound or the order of two steps of a shared case
//! file at a time (`shared_case_matrix/mutants.rs`), loads each changed file through the suite's own loader, and runs it
//! on the scripted provider and on this crate's `eidnara-host` behind the conformance crate's build provider.
//! `wrong_answers_on_both_runners` leaves the files as they stand and puts one wrong answer at a time between a provider
//! and the suite (`shared_case_matrix/faults.rs`), over the scripted provider and over the real build alike.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[path = "support/cargo_build.rs"]
mod cargo_build;
#[path = "shared_case_matrix/faults.rs"]
mod faults;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;
#[path = "shared_case_matrix/listing.rs"]
mod listing;
#[path = "shared_case_matrix/mutants.rs"]
mod mutants;
#[allow(dead_code)]
#[path = "portable_gateway/sequences.rs"]
mod sequences;
#[path = "shared_case_matrix/stating.rs"]
mod stating;

use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Instant;

use faults::{FAULTS, Wrong};
use gateway_process::{private_dir, seeding_launcher};
use portable_conformance::{
    BuildProvider, Case, CaseResult, Launch, Provider, Report, ScriptedProvider, Step, StoreState,
    fixtures_dir, fixtures_version_2_dir, load_cases, run,
};
use portable_contract::DEADLINE_MS;
use serde_json::{Value, json};

/// The host revision the runs pass in, which each report names.
const HOST_REVISION: &str = "shared-case-matrix";

/// A data root behind a symbolic link, a development payload and the launch of this crate's binary over it, as
/// `portable_build.rs` makes them.
struct Build {
    scratch: tempfile::TempDir,
    launcher: PathBuf,
}

impl Build {
    fn new() -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        let mut tool = (std::fs::OpenOptions::new().write(true).create_new(true))
            .mode(0o700)
            .open(payload.join("bin/tool"))
            .expect("a new program");
        tool.write_all(b"#dev-binary-bytes")
            .expect("the program's text");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(scratch.path().join("data"))
            .expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        let launcher = seeding_launcher(scratch.path());
        Self { scratch, launcher }
    }

    fn provider(&self) -> BuildProvider {
        let launch = Launch {
            launcher: self.launcher.clone(),
            start_args: vec![
                "--payload-dir".into(),
                self.scratch.path().join("payload").into_os_string(),
            ],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        };
        BuildProvider::new(launch, &self.scratch.path().join("link")).expect("the provider")
    }

    /// The data root's real path.
    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }
}

/// One case file as it stands in the tree.
pub struct Original {
    /// 1 for `fixtures`, 2 for `fixtures-version-2`.
    pub version: u8,
    pub file: String,
    pub value: Value,
}

/// The case files of both directories whose names open with one of `prefixes`, in the order of their paths.
fn originals(prefixes: &[&str]) -> Vec<Original> {
    let mut found = Vec::new();
    for (version, dir) in [(1, fixtures_dir()), (2, fixtures_version_2_dir())] {
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .expect("the directory lists")
            .map(|entry| entry.expect("an entry").file_name())
            .filter_map(|name| name.into_string().ok())
            .filter(|name| prefixes.iter().any(|prefix| name.starts_with(prefix)))
            .collect();
        names.sort();
        for file in names {
            let text = std::fs::read_to_string(dir.join(&file)).expect("a case file");
            let value = serde_json::from_str(&text).expect("a case file's JSON");
            found.push(Original {
                version,
                file,
                value,
            });
        }
    }
    found
}

/// The directory the rows are written under.
fn out_dir() -> PathBuf {
    let dir = std::env::var_os("SHARED_CASE_MATRIX_OUT").map_or_else(
        || Path::new(env!("CARGO_TARGET_TMPDIR")).join("shared-case-matrix"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&dir).expect("the directory of the rows");
    dir
}

/// `value` as the suite's loader reads it from a directory of its own under `out`, or the loader's refusal.
fn loaded(out: &Path, id: &str, file: &str, value: &Value) -> Result<Case, String> {
    let dir = out.join("files").join(id);
    std::fs::create_dir_all(&dir).expect("a changed file's directory");
    let text = serde_json::to_string_pretty(value).expect("a case encodes");
    std::fs::write(dir.join(file), text).expect("a changed file");
    let mut cases = load_cases(&dir).map_err(|refusal| refusal.to_string())?;
    Ok(cases.remove(0))
}

/// A case's result as a report prints it.
fn said(result: &CaseResult) -> Value {
    serde_json::to_value(result).expect("a result encodes")
}

/// The scripted provider as the conformance crate's own tests run a directory's cases on it: the provider of version 1
/// for the release's, and the one that lists every operation and serves a `write` for version 2's.
fn scripted_for(version: u8) -> ScriptedProvider {
    match version {
        1 => ScriptedProvider::new(),
        _ => ScriptedProvider::optional_operations().with_write(),
    }
}

/// Whether the lane that holds two providers to each other carries each step of the case, as
/// `portable_build/shared_cases.rs` decides it.
fn carried(case: &Case) -> bool {
    let valid = |deadline_ms| (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&deadline_ms);
    case.steps.iter().all(|step| match step {
        Step::Bind(bind) => bind.extra.is_empty(),
        Step::Find(find) => find.extra.is_empty() && valid(find.deadline_ms),
        Step::Read(read) => read.extra.is_empty() && valid(read.deadline_ms),
        Step::Caution(_) | Step::Hide(_) | Step::Reach(_) | Step::End(_) => false,
        Step::Write(_) | Step::Capture(_) => false,
        Step::Store(state) => !matches!(state, StoreState::Behind { .. }),
        Step::Workspace(_) | Step::Put(_) | Step::Correct(_) | Step::Retire(_) | Step::Close(_) => {
            true
        }
    })
}

/// What the lane says of the case as one sequence on the two providers: `alike`, the first step at which they differ with
/// both answers, `not carried`, or the runner's own refusal of the sequence.
fn alike(seed: u64, case: &Case, first: &mut dyn Provider, second: &mut dyn Provider) -> Value {
    if !carried(case) {
        return json!("not carried");
    }
    let mut steps = case.steps.clone();
    for step in &mut steps {
        match step {
            Step::Find(find) => find.deadline_ms = DEADLINE_MS.1,
            Step::Read(read) => read.deadline_ms = DEADLINE_MS.1,
            _ => {}
        }
    }
    let sequence = sequences::Sequence {
        scan_bound: case.scan_bound,
        steps,
        unmasked: sequences::Unmasked::default(),
    };
    let ran = catch_unwind(AssertUnwindSafe(|| {
        sequences::run(seed, &sequence, first, second)
            .map(drop)
            .map_err(|difference| {
                let [one, other] = &difference.answers;
                json!({"differs": {"step": difference.step, "in": difference.what, "first": one.1, "second": other.1}})
            })
    }));
    match ran {
        Ok(Ok(())) => json!("alike"),
        Ok(Err(difference)) => difference,
        Err(panic) => {
            let text = (panic.downcast_ref::<String>().cloned())
                .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()));
            json!({"refused": text.unwrap_or_default()})
        }
    }
}

fn in_chunks<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    work: impl Fn(&[T]) -> Vec<R> + Sync,
) -> Vec<R> {
    // `work` over `items` in at most `workers` chunks at once, with the results in the items' order.
    let size = items.len().div_ceil(workers).max(1);
    let work = &work;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (items.chunks(size))
            .map(|chunk| scope.spawn(move || work(chunk)))
            .collect();
        (handles.into_iter())
            .flat_map(|handle| handle.join().expect("a worker"))
            .collect()
    })
}

/// How many real builds run at once, each under a data root of its own.
const BUILDS: usize = 8;

/// Each case's result on a real build, in order, and the build's identity.
fn on_real_builds(cases: &[Case]) -> Vec<(Value, String)> {
    in_chunks(cases, BUILDS, |chunk| {
        let build = Build::new();
        let mut provider = build.provider();
        let report = run(&mut provider, chunk, HOST_REVISION);
        if let Err(error) = provider.stop() {
            eprintln!("a real build did not stop cleanly: {}", error.0);
        }
        let results = report.cases.iter().map(|case| said(&case.result));
        results
            .map(|result| (result, report.build.clone()))
            .collect()
    })
}

fn write_rows(out: &Path, file: &str, rows: &[Value]) {
    let mut text = String::new();
    for row in rows {
        text.push_str(&row.to_string());
        text.push('\n');
    }
    std::fs::write(out.join(file), text).expect("the rows are written");
}

fn results(report: &Report) -> Vec<Value> {
    report.cases.iter().map(|case| said(&case.result)).collect()
}
fn lane_rows(queued: &[(usize, Case, u8)], rows: &[Value]) -> Vec<Value> {
    // The lane's word for each queued case, the cases of an expectation's change apart: the lane reads no expectation.
    let seeded: Vec<(u64, &(usize, Case, u8))> = (0..).zip(queued).collect();
    in_chunks(&seeded, BUILDS, |chunk| {
        let build = Build::new();
        let mut real = build.provider();
        let mut said = Vec::new();
        for (seed, (at, case, _)) in chunk {
            if rows[*at]["class"] == "expectation" {
                said.push(json!("reads no expectation"));
                continue;
            }
            let mut scripted = ScriptedProvider::both_versions();
            said.push(alike(*seed, case, &mut scripted, &mut real));
        }
        if let Err(error) = real.stop() {
            eprintln!("a real build did not stop cleanly: {}", error.0);
        }
        said
    })
}

#[test]
#[ignore = "a measurement of a prototype: each changed file runs on a real build"]
fn case_mutants_on_both_runners() {
    let out = out_dir();
    let began = Instant::now();
    let mut rows = Vec::new();
    let mut queued: Vec<(usize, Case, u8)> = Vec::new();
    // The shared files, or the files whose names open with the prefix that `SHARED_CASE_MATRIX_FILES` names; an empty
    // prefix takes every file of both directories.
    let prefix =
        std::env::var("SHARED_CASE_MATRIX_FILES").unwrap_or_else(|_| "shared-case-".to_owned());
    for original in &originals(&[prefix.as_str()]) {
        let mut changed = vec![mutants::Mutant::control(original)];
        changed.extend(mutants::of(original));
        for mutant in changed {
            let mut row = json!({
                "id": mutant.id, "file": original.file, "version": original.version,
                "class": mutant.class, "step": mutant.step, "change": mutant.change,
            });
            match loaded(&out, &mutant.id, &original.file, &mutant.value) {
                Ok(case) => queued.push((rows.len(), case, original.version)),
                Err(refusal) => row["load"] = json!(refusal),
            }
            rows.push(row);
        }
    }
    for version in [1, 2] {
        let of: Vec<&(usize, Case, u8)> = (queued.iter())
            .filter(|(_, _, held)| *held == version)
            .collect();
        let cases: Vec<Case> = of.iter().map(|(_, case, _)| case.clone()).collect();
        let report = run(&mut scripted_for(version), &cases, HOST_REVISION);
        for ((at, _, _), result) in of.iter().zip(results(&report)) {
            rows[*at]["scripted"] = result;
        }
    }
    let cases: Vec<Case> = queued.iter().map(|(_, case, _)| case.clone()).collect();
    let report = run(&mut scripted_for(2), &cases, HOST_REVISION);
    for ((at, _, _), result) in queued.iter().zip(results(&report)) {
        rows[*at]["scripted_serving_both_versions"] = result;
    }
    let scripted_took = began.elapsed();
    let real = on_real_builds(&cases);
    for ((at, _, _), (result, identity)) in queued.iter().zip(real) {
        rows[*at]["real"] = result;
        rows[*at]["build"] = json!(identity);
    }
    let real_took = began.elapsed();
    let lanes = lane_rows(&queued, &rows);
    for ((at, _, _), lane) in queued.iter().zip(lanes) {
        rows[*at]["lane"] = lane;
    }
    write_rows(&out, "case-mutants.jsonl", &rows);
    println!(
        "{} changed files, {} loaded; the scripted runs ended at {:.1} s, the real builds' at {:.1} s, the lane at {:.1} s; rows: {}",
        rows.len(),
        queued.len(),
        scripted_took.as_secs_f64(),
        real_took.as_secs_f64(),
        began.elapsed().as_secs_f64(),
        out.join("case-mutants.jsonl").display()
    );
}

#[test]
#[ignore = "a measurement of a prototype: each wrong answer runs the shared files on a real build"]
fn wrong_answers_on_both_runners() {
    let out = out_dir();
    let began = Instant::now();
    // The shared files and the files of a `write`'s acceptance, or the files whose names open with the prefix that
    // `SHARED_CASE_MATRIX_FILES` names; an empty prefix takes every file of both directories.
    let named = std::env::var("SHARED_CASE_MATRIX_FILES").ok();
    let prefixes = match named.as_deref() {
        Some(prefix) => vec![prefix],
        None => vec!["shared-case-", "write-acceptance-"],
    };
    let files: Vec<(u8, String, Case)> = (originals(&prefixes).iter())
        .map(|original| {
            let id = format!("as-it-stands-{}-{}", original.version, original.file);
            let case = loaded(&out, &id, &original.file, &original.value);
            let (version, file) = (original.version, original.file.clone());
            (version, file, case.expect("the file loads"))
        })
        .collect();
    let all: Vec<Case> = files.iter().map(|(_, _, case)| case.clone()).collect();
    let faults: Vec<(&str, Option<faults::Fault>)> = std::iter::once(("none", None))
        .chain(FAULTS.iter().map(|(name, fault)| (*name, Some(*fault))))
        .collect();
    let rows: Vec<Value> = in_chunks(&faults, BUILDS, |chunk| {
        let mut rows = Vec::new();
        for (name, fault) in chunk {
            let mut scripted = vec![Value::Null; files.len()];
            for version in [1, 2] {
                let of: Vec<usize> = (0..files.len())
                    .filter(|at| files[*at].0 == version)
                    .collect();
                let cases: Vec<Case> = of.iter().map(|at| files[*at].2.clone()).collect();
                let mut inner = scripted_for(version);
                let report = run(&mut Wrong::new(&mut inner, *fault), &cases, HOST_REVISION);
                for (at, result) in of.iter().zip(results(&report)) {
                    scripted[*at] = result;
                }
            }
            let build = Build::new();
            let mut inner = build.provider();
            let report = run(&mut Wrong::new(&mut inner, *fault), &all, HOST_REVISION);
            let real = results(&report);
            let mut lanes = Vec::new();
            for (seed, case) in (0..).zip(&all) {
                let mut first = ScriptedProvider::both_versions();
                let mut second = Wrong::new(&mut inner, *fault);
                lanes.push(alike(seed, case, &mut first, &mut second));
            }
            if let Err(error) = inner.stop() {
                eprintln!("a real build did not stop cleanly: {}", error.0);
            }
            for (at, (version, file, _)) in files.iter().enumerate() {
                rows.push(json!({
                    "fault": name, "file": file, "version": version, "build": report.build,
                    "scripted": scripted[at], "real": real[at], "lane": lanes[at],
                }));
            }
        }
        rows
    });
    write_rows(&out, "wrong-answers.jsonl", &rows);
    println!(
        "{} wrong answers over {} files in {:.1} s; rows: {}",
        FAULTS.len(),
        files.len(),
        began.elapsed().as_secs_f64(),
        out.join("wrong-answers.jsonl").display()
    );
}
#[test]
#[ignore = "a prototype's record, which holds nothing"]
fn the_joint_result_of_the_shared_cases() {
    // One record of the shared files on both runners: the three names that the source's statement asks of a joint
    // result, then each file with the versions its Binds offer, its result on the scripted provider, its result on a
    // real build and the lane's word, and the files that one runner alone ran.
    let out = out_dir();
    let files = originals(&["shared-case-"]);
    let cases: Vec<Case> = (files.iter())
        .map(|original| {
            let id = format!("joint-{}-{}", original.version, original.file);
            loaded(&out, &id, &original.file, &original.value).expect("the file loads")
        })
        .collect();
    let mut scripted = vec![Value::Null; cases.len()];
    let mut scripted_identity = String::new();
    for version in [1, 2] {
        let of: Vec<usize> = (0..files.len())
            .filter(|at| files[*at].version == version)
            .collect();
        let run_on: Vec<Case> = of.iter().map(|at| cases[*at].clone()).collect();
        let report = run(&mut scripted_for(version), &run_on, HOST_REVISION);
        scripted_identity.clone_from(&report.build);
        for (at, result) in of.iter().zip(results(&report)) {
            scripted[*at] = result;
        }
    }
    let build = Build::new();
    let mut real = build.provider();
    let report = run(&mut real, &cases, HOST_REVISION);
    let mut lanes = Vec::new();
    for (seed, case) in (0..).zip(&cases) {
        let mut first = ScriptedProvider::both_versions();
        lanes.push(alike(seed, case, &mut first, &mut real));
    }
    real.stop().expect("the daemon stops");
    let mut rows = Vec::new();
    for (at, original) in files.iter().enumerate() {
        let mut offered: Vec<u32> = (cases[at].steps.iter())
            .filter_map(|step| match step {
                Step::Bind(bind) => Some(bind.versions.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        offered.sort_unstable();
        offered.dedup();
        rows.push(json!({
            "file": original.file, "versions_offered": offered, "scripted": scripted[at],
            "real": said(&report.cases[at].result), "lane": lanes[at],
        }));
    }
    let ran = |row: &Value, runner: &str| row[runner]["result"] == "pass";
    let by_both = rows
        .iter()
        .filter(|row| ran(row, "scripted") && ran(row, "real"));
    let by_both = by_both.count();
    let by_one: Vec<&Value> = (rows.iter())
        .filter(|row| ran(row, "scripted") != ran(row, "real"))
        .map(|row| &row["file"])
        .collect();
    let joint = json!({
        "host_revision": report.host_revision, "eidnara_build": report.build,
        "contract_version": report.contract_version, "scripted_provider": scripted_identity,
        "passed_on_both": by_both, "passed_on_one_alone": by_one, "files": rows.len(), "cases": rows,
    });
    let text = serde_json::to_string_pretty(&joint).expect("the record encodes");
    std::fs::write(out.join("joint-result.json"), text).expect("the record is written");
    println!(
        "{by_both} of {} shared files passed on both runners; on one alone: {by_one:?}; record: {}",
        rows.len(),
        out.join("joint-result.json").display()
    );
}
#[test]
#[ignore = "a measurement of a prototype, which holds nothing"]
fn the_files_of_a_caution_and_a_hide_on_a_real_build() {
    // The release's four files that state a caution or hide a memory, and the variant of `hide.json` beside this
    // prototype, on the scripted provider, on a real build as it stands, and on a real build whose provider states the
    // caution and the hide through the product's commit route (`shared_case_matrix/stating.rs`) behind a Bind answer that
    // lists the cautioned source (`shared_case_matrix/listing.rs`).
    let out = out_dir();
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/shared_case_matrix");
    let files = [
        (fixtures_dir(), "hide.json"),
        (fixtures_dir(), "host-records-beside-hidden.json"),
        (fixtures_dir(), "label-cautioned.json"),
        (fixtures_dir(), "shared-case-3-fresh-run-behind-a-hide.json"),
        (own, "hide-neutral.json"),
    ];
    let cases: Vec<Case> = (files.iter())
        .map(|(dir, file)| {
            let text = std::fs::read_to_string(dir.join(file)).expect("a case file");
            let value = serde_json::from_str(&text).expect("a case file's JSON");
            loaded(&out, &format!("stated-{file}"), file, &value).expect("the file loads")
        })
        .collect();
    let scripted = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    let build = Build::new();
    let mut plain = build.provider();
    let as_it_stands = run(&mut plain, &cases, HOST_REVISION);
    plain.stop().expect("the daemon stops");
    let build = Build::new();
    let mut stating = listing::Listing(stating::Stating::new(build.provider(), &build.data_root()));
    let stated = run(&mut stating, &cases, HOST_REVISION);
    stating.0.stop().expect("the daemon stops");
    let mut rows = Vec::new();
    for (at, (_, file)) in files.iter().enumerate() {
        let row = json!({
            "file": file, "build": stated.build, "scripted": said(&scripted.cases[at].result),
            "real_build_as_it_stands": said(&as_it_stands.cases[at].result),
            "real_build_sent_the_statements": said(&stated.cases[at].result),
        });
        println!("{row}");
        rows.push(row);
    }
    write_rows(&out, "real-build-unserved-files.jsonl", &rows);
    // The same on the pinned build of the contract's release, where `SHARED_CASE_MATRIX_PINNED` is set: the build that
    // the release's manifest lists these files as not served on.
    if std::env::var_os("SHARED_CASE_MATRIX_PINNED").is_some() {
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let repository = std::fs::canonicalize(repository).expect("the repository's root");
        let scratch = private_dir();
        let data = scratch.path().join("data");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(&data)
            .expect("the data root");
        let data = std::fs::canonicalize(&data).expect("the data root resolves");
        let pinned = BuildProvider::from_release(&repository, &data).expect("the pinned build");
        let mut pinned = listing::Listing(stating::Stating::new(pinned, &data));
        let stated = run(&mut pinned, &cases, HOST_REVISION);
        pinned.0.stop().expect("the daemon stops");
        for (at, (_, file)) in files.iter().enumerate() {
            let row = json!({
                "file": file, "build": stated.build,
                "pinned_build_sent_the_statements": said(&stated.cases[at].result),
            });
            println!("{row}");
        }
    }
    // Further case files of the caller's, such as a changed copy of one of the four, on the same two providers.
    if let Some(extra) = std::env::var_os("SHARED_CASE_MATRIX_EXTRA") {
        let cases = load_cases(Path::new(&extra)).expect("the further files load");
        let scripted = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
        let build = Build::new();
        let provider = stating::Stating::new(build.provider(), &build.data_root());
        let mut provider = listing::Listing(provider);
        let stated = run(&mut provider, &cases, HOST_REVISION);
        provider.0.stop().expect("the daemon stops");
        for (at, case) in cases.iter().enumerate() {
            let row = json!({
                "case": case.name, "scripted": said(&scripted.cases[at].result),
                "real_build_sent_the_statements": said(&stated.cases[at].result),
            });
            println!("{row}");
        }
    }
}
