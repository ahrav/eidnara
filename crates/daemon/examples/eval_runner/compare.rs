//! The shell of a comparison run. One step scores it: it reads a run's directory, a labels file
//! and an optional thresholds file, and writes one file of scores. The other reports it, from a
//! run's directory and its scores.

use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use eval_core::{
    IsolationDaemon, IsolationRecord, ReportRefused, ReportedRun, ScoreRefused,
    parse_comparison_labels, parse_comparison_manifest, parse_comparison_record,
    parse_comparison_scores, parse_comparison_thresholds, parse_fault_registry,
    parse_isolation_record, report_comparison, score_comparison,
};
use serde_json::{Value, json};

use super::campaign::{
    parse_flags, parse_flags_with_optional, prepare_publish, publish_file, sha256_hex,
};
use super::stale::publish;

pub const USAGE: &str =
    "compare-score --run <dir> --labels <file> [--thresholds <file>] --out <file>";
pub const REPORT_USAGE: &str = "compare-report --run <dir> --scores <file> --out <dir>";

/// The names under which `packages/e2e-tests/scripts/eval-compare.ts` leaves the records of the isolation cases that no
/// report may read: behind a failed target, behind a changed checkout or binary, and ahead of the look at both.
const SET_ASIDE: [&str; 3] = [
    "isolation-of-a-failed-target",
    "isolation-of-a-changed-checkout",
    "isolation-unchecked",
];

fn refused(path: &Path, error: impl Display) -> io::Error {
    io::Error::other(format!("{path:?}: {error}"))
}

fn read<T, E: Display>(path: &Path, parse: fn(&str) -> Result<T, E>) -> io::Result<T> {
    let text = fs::read_to_string(path).map_err(|error| refused(path, error))?;
    parse(&text).map_err(|error| refused(path, error))
}

/// The entries of `dir` in the order of their names.
fn entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = fs::read_dir(dir).map_err(|error| refused(dir, error))?;
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = paths.collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    Ok(paths)
}

/// Reads the files of `dir` that end in `extension`, in the order of their names.
fn read_all<T, E: Display>(
    dir: &Path,
    extension: &str,
    parse: fn(&str) -> Result<T, E>,
) -> io::Result<Vec<T>> {
    let mut paths = entries(dir)?;
    paths.retain(|path| path.extension() == Some(OsStr::new(extension)));
    paths.iter().map(|path| read(path, parse)).collect()
}

/// Reads the case records of `dir`, which may be absent. The fixture daemon's record is optional, so one under a name that
/// no reader takes would go missing with the fault that it holds: an entry that is no `.json` is refused.
fn read_isolation(dir: &Path) -> io::Result<Vec<IsolationRecord>> {
    if !dir.try_exists()? {
        return Ok(Vec::new());
    }
    let other = |path: &PathBuf| path.extension() != Some(OsStr::new("json"));
    match entries(dir)?.into_iter().find(other) {
        Some(other) => Err(refused(&other, "is no case record by its name")),
        None => read_all(dir, "json", parse_isolation_record),
    }
}

/// Scores the records of `--run`, its `*.jsonl` files in the order of their names, writes the
/// scores to `--out` and returns the line to print: that path and the file's SHA-256.
pub fn score(args: impl Iterator<Item = String>) -> io::Result<Value> {
    let flags = ["run", "labels", "out"];
    let values = parse_flags_with_optional(args, &flags, &["thresholds"], USAGE)
        .map_err(io::Error::other)?;
    let (run, out) = (Path::new(&values["run"]), Path::new(&values["out"]));
    let manifest = read(&run.join("manifest.json"), parse_comparison_manifest)?;
    let labels_path = Path::new(&values["labels"]);
    let labels = read(labels_path, parse_comparison_labels)?;
    let read_bounds = |path: &String| read(Path::new(path), parse_comparison_thresholds);
    let thresholds = values.get("thresholds").map(read_bounds).transpose()?;
    let records = read_all(run, "jsonl", parse_comparison_record)?;
    let scores = score_comparison(&manifest, records, &labels, thresholds.as_ref());
    let scores = scores.map_err(|error| match error {
        ScoreRefused::Labels { .. } => refused(labels_path, format!("{error} beside {run:?}")),
        _ => refused(run, error),
    })?;
    let mut bytes = serde_json::to_vec_pretty(&scores)?;
    bytes.push(b'\n');
    let name = out.file_name().and_then(OsStr::to_str);
    // `Path::file_name` ignores trailing separators, so the suffix check uses the original `out` string.
    let name = name.filter(|name| values["out"].ends_with(name) && !name.ends_with(".jsonl"));
    let name = name.ok_or_else(|| refused(out, "names no file for scores"))?;
    let written = publish(out.parent().unwrap_or(out), name, &bytes).map_err(io::Error::other)?;
    Ok(json!({ "scores": written, "sha256": sha256_hex(&bytes) }))
}

/// Reports the run of `--run` with its `--scores` and writes `report.md` and, where the run allows
/// one, `gate.json` into `--out`, which may hold neither. Returns the line to print: the path and
/// the SHA-256 of each file written and, with no gate object, each cause.
pub fn report(args: impl Iterator<Item = String>) -> io::Result<Value> {
    let values =
        parse_flags(args, &["run", "scores", "out"], REPORT_USAGE).map_err(io::Error::other)?;
    let [run, scores, out] = ["run", "scores", "out"].map(|name| Path::new(&values[name]));
    let (records, isolation) = (run.join("records"), run.join("isolation"));
    let (manifest, faults) = (records.join("manifest.json"), run.join("fault-cases.tsv"));
    // A target that failed ahead of its first record leaves an empty directory, in which nothing stands.
    let holds = |name: &&str| fs::read_dir(run.join(name)).is_ok_and(|mut at| at.next().is_some());
    let set_aside = SET_ASIDE.into_iter().find(holds);
    // A file with no test case that passed or failed, or that cannot be read, is no result, and the report is written all
    // the same.
    let ended = |result: &str| {
        let count = |element| result.matches(element).count();
        count("<testcase") > count("<skipped")
    };
    let older_store = fs::read_to_string(run.join("older-store.xml"));
    let reported = report_comparison(&ReportedRun {
        manifest: read(&manifest, parse_comparison_manifest)?,
        records: read_all(&records, "jsonl", parse_comparison_record)?,
        scores: read(scores, parse_comparison_scores)?,
        isolation: read_isolation(&isolation)?,
        faults: (faults.try_exists()?)
            .then(|| read(&faults, parse_fault_registry))
            .transpose()?,
        set_aside: set_aside.map(str::to_string),
        older_store: older_store.is_ok_and(|result| ended(&result)),
    });
    let reported = reported.map_err(|error| {
        let said = match error {
            ReportRefused::Isolation { case, daemon } => {
                let daemon = match daemon {
                    IsolationDaemon::Build => "build",
                    IsolationDaemon::Fixture => "fixture",
                };
                format!("two records of case {case} on the {daemon} daemon")
            }
            _ => format!("{error} beside {scores:?}"),
        };
        refused(run, said)
    })?;
    // Both names are held free whatever the run allows: an earlier gate object would stand beside a
    // report that has none.
    let unwritten = |(path, kind): (PathBuf, io::ErrorKind)| refused(&path, kind);
    prepare_publish(out, &["report.md", "gate.json"]).map_err(unwritten)?;
    let write = |name: &str, bytes: &[u8]| {
        let path = out.join(name);
        publish_file(&path, bytes).map_err(unwritten)?;
        Ok::<_, io::Error>(json!({ "path": path, "sha256": sha256_hex(bytes) }))
    };
    // The report comes last, so one that stands is of a step that ended, and without a gate object
    // beside it of a run that has none.
    let (name, gate) = match reported.gate {
        Ok(gate) => (
            "gate",
            write("gate.json", format!("{gate:#}\n").as_bytes())?,
        ),
        Err(mut causes) => {
            // Each case is short then, and this is why.
            causes.extend(set_aside.map(|name| json!({ "isolation_set_aside": name })));
            ("no_gate", json!(causes))
        }
    };
    let report = write("report.md", reported.text.as_bytes())?;
    Ok(json!({ "report": report, name: gate }))
}

#[cfg(test)]
mod tests {
    use eval_core::CellDisagreement;

    use super::*;

    const TESTDATA: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../eval-core/testdata/compare/"
    );

    const VALUES: [&str; 14] = [
        "48213",
        "30111",
        "27654",
        "amber-fox-12",
        "teal-heron-7",
        "dusty-rose-5",
        "/workspace",
        "733",
        "7919",
        "8831",
        "9011",
        "5519",
        "60013",
        "7907",
    ];

    /// Scores `run` with the invented labels and the arguments of `also`.
    fn score_with(run: &Path, out: &Path, also: &[&str]) -> io::Result<Value> {
        let labels = format!("{TESTDATA}labels.json");
        score_by(run, Path::new(&labels), out, also)
    }

    fn score_by(run: &Path, labels: &Path, out: &Path, also: &[&str]) -> io::Result<Value> {
        let [run, labels, out] = [run, labels, out].map(|path| path.to_str().unwrap());
        let args = ["--run", run, "--labels", labels, "--out", out];
        score(args.iter().chain(also).map(|arg| arg.to_string()))
    }

    /// Scores `run` with the invented labels and thresholds.
    fn score_into(run: &Path, out: &Path) -> io::Result<Value> {
        let thresholds = format!("{TESTDATA}thresholds.json");
        score_with(run, out, &["--thresholds", &thresholds])
    }

    #[test]
    fn the_invented_run_is_scored_into_the_file_that_the_line_names() {
        let dir = tempfile::tempdir().unwrap();
        let run = Path::new(TESTDATA).join("run-invented");
        let out = dir.path().join("made/scores.json");
        let line = score_into(&run, &out).unwrap();
        let written = fs::read(&out).unwrap();
        assert_eq!(
            line,
            json!({ "scores": out, "sha256": sha256_hex(&written) })
        );
        let scores: Value = serde_json::from_slice(&written).unwrap();
        let text = String::from_utf8(written).unwrap();
        for value in VALUES {
            assert!(!text.contains(value), "{value}");
        }
        // One of the invented run's four tasks is answered as its label says.
        let correct = json!({ "numerator": 1, "denominator": 4 });
        assert_eq!(scores["scores"][0]["correctness"], correct);
        assert_eq!(scores["verdicts"]["cost"]["tokens"], "not_met");

        // With no thresholds file there is no verdict.
        let figures = dir.path().join("figures.json");
        score_with(&run, &figures, &[]).unwrap();
        let mut without: Value = serde_json::from_slice(&fs::read(figures).unwrap()).unwrap();
        assert!(without.get("verdicts").is_none());
        without["verdicts"] = scores["verdicts"].clone();
        assert_eq!(without, scores);

        // A thresholds file that is refused ends the step, and no figures are written without it.
        let other_form = format!("{TESTDATA}labels.json");
        let unwritten = dir.path().join("unwritten.json");
        let refused = score_with(&run, &unwritten, &["--thresholds", &other_form]).unwrap_err();
        let form = fs::read_to_string(&other_form).unwrap();
        let fault = parse_comparison_thresholds(&form).unwrap_err();
        assert_eq!(refused.to_string(), format!("{other_form:?}: {fault}"));
        assert_eq!(fault.member.as_deref(), Some("schema"));
        assert!(!unwritten.exists());
        let labels = dir.path().join("labels.json");
        let refused_labels = |from, to| {
            let planted = form.replacen(from, to, 1);
            fs::write(&labels, &planted).unwrap();
            let refused = score_by(&run, &labels, &unwritten, &[]).unwrap_err();
            assert!(!unwritten.exists());
            (refused.to_string(), parse_comparison_labels(&planted).err())
        };
        let (refused, fault) = refused_labels(r#""capture""#, r#""48213""#);
        let fault = fault.unwrap();
        assert_eq!(refused, format!("{labels:?}: {fault}"));
        assert_eq!(fault.member.as_deref(), Some("entry"));
        let (refused, fault) = refused_labels("invented-workflow", "48213-workflow");
        assert_eq!(fault, None);
        let member = "workflow";
        let fault = ScoreRefused::Labels { member };
        assert_eq!(refused, format!("{labels:?}: {fault} beside {run:?}"));

        // A file that stands is refused and is left as it was, with nothing beside it.
        fs::write(&out, "an earlier scoring").unwrap();
        let refused = score_into(&run, &out).unwrap_err().to_string();
        assert!(refused.contains("scores.json"), "{refused}");
        assert_eq!(fs::read(&out).unwrap(), b"an earlier scoring");
        assert_eq!(fs::read_dir(out.parent().unwrap()).unwrap().count(), 1);
        let made = dir.path().join("made");
        let no_file = ["again.json/", "again.json/.", "again.jsonl"].map(|name| made.join(name));
        for no_file in ["", ".", "/"].map(PathBuf::from).iter().chain(&no_file) {
            let refused = score_into(&run, no_file).unwrap_err();
            assert!(refused.to_string().contains("names no file"), "{refused}");
        }
        assert_eq!(fs::read_dir(made).unwrap().count(), 1);
    }

    /// Rejects a step that writes over a file or beside an earlier gate object, one that reads a
    /// file of the checkout in the place of one that the run lacks, and one that leaves a report of
    /// a run that it refuses.
    #[test]
    fn a_run_is_reported_from_its_own_directory_into_files_that_do_not_stand() {
        let stored = Path::new(TESTDATA).join("run-invented-report");
        let scores = stored.join("scores.json");
        let report_into = |run: &Path, out: &Path| {
            let [run, scores, out] = [run, &scores, out].map(|path| path.to_str().unwrap());
            let args = ["--run", run, "--scores", scores, "--out", out];
            report(args.iter().map(|arg| arg.to_string()))
        };
        let unused = report(["--runs".to_string()].into_iter()).unwrap_err();
        let usage = "compare-report --run <dir> --scores <file> --out <dir>";
        assert!(unused.to_string().ends_with(usage), "{unused}");
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("made");
        let names = ["report.md", "gate.json"];
        let line = report_into(&stored, &out).unwrap();
        for (member, name) in ["report", "gate"].into_iter().zip(names) {
            let written = fs::read(out.join(name)).unwrap();
            assert_eq!(written, fs::read(stored.join(name)).unwrap(), "{name}");
            let expected = json!({ "path": out.join(name), "sha256": sha256_hex(&written) });
            assert_eq!(line[member], expected);
        }
        assert_eq!(line.as_object().unwrap().len(), 2);

        // A directory of records alone has a report and no gate object.
        let run = dir.path().join("records-alone");
        fs::create_dir_all(run.join("records")).unwrap();
        for entry in fs::read_dir(stored.join("records")).unwrap() {
            let from = entry.unwrap().path();
            fs::copy(&from, run.join("records").join(from.file_name().unwrap())).unwrap();
        }
        // Either file that stands ends the step, and nothing is written beside it: the gate object
        // of an earlier step also where this run has none.
        for (place, (run, name)) in [(&stored, names[0]), (&stored, names[1]), (&run, names[1])]
            .into_iter()
            .enumerate()
        {
            let out = dir.path().join(format!("holds-{place}"));
            fs::create_dir(&out).unwrap();
            fs::write(out.join(name), "an earlier step").unwrap();
            let refused = report_into(run, &out).unwrap_err().to_string();
            assert!(refused.contains(name), "{refused}");
            assert_eq!(fs::read(out.join(name)).unwrap(), b"an earlier step");
            assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
        }
        let out = dir.path().join("no-gate");
        let line = report_into(&run, &out).unwrap();
        assert_eq!(line["no_gate"].as_array().map(Vec::len), Some(6), "{line}");
        assert_eq!(line.get("gate"), None);
        assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
        let text = fs::read_to_string(out.join("report.md")).unwrap();
        for title in ["### Fault cases", "### Isolation cases"] {
            assert!(
                text.contains(&format!("{title}\n\n- not stated\n")),
                "{text}"
            );
        }

        let manifest = run.join("records/manifest.json");
        let text = fs::read_to_string(&manifest).unwrap();
        fs::write(
            &manifest,
            text.replacen("  \"contract_version\": 2,\n", "", 1),
        )
        .unwrap();
        let out = dir.path().join("unwritten");
        let refused = report_into(&run, &out).unwrap_err().to_string();
        let member = "contract_version";
        let fault = ReportRefused::Manifest { member };
        assert_eq!(refused, format!("{run:?}: {fault} beside {scores:?}"));
        assert!(!out.exists());
        fs::write(&manifest, text).unwrap();
        // A run whose first arm ended it started no test, and has the registry's copy all the same.
        fs::copy(stored.join("fault-cases.tsv"), run.join("fault-cases.tsv")).unwrap();
        // The form that `bun test --reporter=junit` writes.
        let failed = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"bun test\" tests=\"1\" failures=\"1\">\n  \
                      <testsuite name=\"invented.test.ts\" tests=\"1\" failures=\"1\">\n    <testcase name=\"invented\" \
                      classname=\"\" time=\"0.1\">\n      <failure type=\"AssertionError\" />\n    </testcase>\n  \
                      </testsuite>\n</testsuites>\n";
        let result = run.join("older-store.xml");
        let found = |out: &str| {
            let out = dir.path().join(out);
            report_into(&run, &out).unwrap();
            let text = fs::read_to_string(out.join("report.md")).unwrap();
            let (_, found) = text.split_once("this report found results of: ").unwrap();
            found
                .split_once(".\n\n| case | evidence |")
                .unwrap()
                .0
                .to_string()
        };
        assert_eq!(found("no-test"), "none");
        fs::create_dir(&result).unwrap();
        assert_eq!(found("a-directory"), "none");
        fs::remove_dir(&result).unwrap();
        fs::write(&result, "").unwrap();
        assert_eq!(found("an-empty-file"), "none");
        let skipped = failed.replace(r#"<failure type="AssertionError" />"#, "<skipped />");
        assert!(skipped.contains("<skipped"));
        fs::write(&result, skipped).unwrap();
        assert_eq!(found("a-skipped-test"), "none");
        fs::write(&result, failed).unwrap();
        assert_eq!(found("a-failed-test"), "older-store");
        // Whole records under a name that no report reads are named on the page, where one is cut short too, and give no gate.
        // The names are the command's, written out: records under a name that the step forgets go unnamed on the page.
        let names = [
            "isolation-of-a-failed-target",
            "isolation-of-a-changed-checkout",
            "isolation-unchecked",
        ];
        for name in names {
            let aside = run.join(name);
            fs::create_dir(&aside).unwrap();
            let out = dir.path().join(format!("beside-an-empty-{name}"));
            let line = report_into(&run, &out).unwrap();
            assert_eq!(line["no_gate"].as_array().map(Vec::len), Some(6), "{line}");
            let text = fs::read_to_string(out.join("report.md")).unwrap();
            assert!(
                text.contains("### Isolation cases\n\n- not stated\n"),
                "{text}"
            );
            for entry in fs::read_dir(stored.join("isolation")).unwrap() {
                let from = entry.unwrap().path();
                fs::copy(&from, aside.join(from.file_name().unwrap())).unwrap();
            }
            fs::write(aside.join("case-7-build.json"), "{").unwrap();
            let out = dir.path().join(format!("beside-{name}"));
            let line = report_into(&run, &out).unwrap();
            let causes = line["no_gate"].as_array().unwrap();
            assert_eq!(causes.len(), 7, "{line}");
            assert_eq!(causes[6], json!({ "isolation_set_aside": name }));
            let text = fs::read_to_string(out.join("report.md")).unwrap();
            let said = format!(
                "The records of the isolation cases stand in `{name}`, which no report reads."
            );
            assert!(
                text.contains(&format!("### Isolation cases\n\n- {said}\n")),
                "{text}"
            );
            assert!(
                text.contains(&format!("found results of: older-store. {said}\n")),
                "{text}"
            );
            fs::remove_dir_all(&aside).unwrap();
        }
        // The scores have no part in a second record of one case and daemon.
        let isolation = run.join("isolation");
        fs::create_dir(&isolation).unwrap();
        for (case, daemon) in [(2, "build"), (1, "fixture")] {
            let record = stored.join(format!("isolation/case-{case}-{daemon}.json"));
            let copies = ["one.json", "other.json"].map(|name| isolation.join(name));
            for copy in &copies {
                fs::copy(&record, copy).unwrap();
            }
            let refused = report_into(&run, &out).unwrap_err().to_string();
            let twice = format!("two records of case {case} on the {daemon} daemon");
            assert_eq!(refused, format!("{run:?}: {twice}"));
            assert!(!out.exists());
            fs::remove_file(&copies[0]).unwrap();
            fs::remove_file(&copies[1]).unwrap();
        }
        // Every record of the build stands, so without the fixture daemon's the gate's object would lack its fault.
        let fault = r#"{"case":2,"daemon":"fixture","probes":{"2.1":{"registered":"prohibited_retention"}}}"#;
        for entry in fs::read_dir(stored.join("isolation")).unwrap() {
            let from = entry.unwrap().path();
            fs::copy(&from, isolation.join(from.file_name().unwrap())).unwrap();
        }
        let other = isolation.join("case-2-fixture.json.copy");
        fs::write(&other, fault).unwrap();
        let refused = report_into(&run, &out).unwrap_err().to_string();
        assert_eq!(refused, format!("{other:?}: is no case record by its name"));
        assert!(!out.exists());
        fs::rename(&other, isolation.join("case-2-fixture.json")).unwrap();
        report_into(&run, &out).unwrap();
        let gate: Value =
            serde_json::from_slice(&fs::read(out.join("gate.json")).unwrap()).unwrap();
        assert_eq!(gate["prohibited_retention"], 4);
    }

    #[test]
    fn a_run_whose_records_differ_in_a_fixed_input_is_refused_by_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let from = |name| fs::read_to_string(format!("{TESTDATA}run-invented/{name}")).unwrap();
        let (manifest, record) = (from("manifest.json"), from("records.jsonl"));
        // Two means of the aged cell, of which the second may have any kind of upkeep.
        let record = record.replacen(r#""age":"fresh""#, r#""age":"aged""#, 1);
        let off = record.replacen(r#""means":"eidnara""#, r#""means":"eidnara_off""#, 1);
        let other_evidence = off.replacen(r#""digest":"c3"#, r#""digest":"ff"#, 1);
        fs::write(dir.path().join("manifest.json"), &manifest).unwrap();
        fs::write(dir.path().join("eidnara.jsonl"), &record).unwrap();
        let out = dir.path().join("scores.json");
        fs::write(dir.path().join("off.jsonl"), &other_evidence).unwrap();
        let refused = score_into(dir.path(), &out).unwrap_err().to_string();
        let member = "evidence";
        let fault = ScoreRefused::Cell(CellDisagreement::Head { member });
        assert_eq!(refused, format!("{:?}: {fault}", dir.path()));
        assert!(!out.exists());
        // The control: the same two records with the input equal are both scored.
        fs::write(dir.path().join("off.jsonl"), &off).unwrap();
        score_into(dir.path(), &out).unwrap();
        let scores: Value = serde_json::from_slice(&fs::read(&out).unwrap()).unwrap();
        let means = |place: usize| scores["scores"][place]["means"].clone();
        assert_eq!([means(0), means(1)], ["eidnara", "eidnara_off"]);
        fs::rename(dir.path().join("eidnara.jsonl"), dir.path().join("z.jsonl")).unwrap();
        fs::remove_file(&out).unwrap();
        score_into(dir.path(), &out).unwrap();
        let scores: Value = serde_json::from_slice(&fs::read(&out).unwrap()).unwrap();
        let means = |place: usize| scores["scores"][place]["means"].clone();
        assert_eq!([means(0), means(1)], ["eidnara_off", "eidnara"]);
        // The scores of the scoring before stand in the run's directory and are no record of it.
        // The record renamed last has the first name, where a directory that lists a renamed file
        // behind the others has it last.
        fs::rename(dir.path().join("z.jsonl"), dir.path().join("a.jsonl")).unwrap();
        let third = dir.path().join("third.json");
        score_into(dir.path(), &third).unwrap();
        let scores: Value = serde_json::from_slice(&fs::read(&third).unwrap()).unwrap();
        let means = |place: usize| scores["scores"][place]["means"].clone();
        assert_eq!([means(0), means(1)], ["eidnara", "eidnara_off"]);
        // A refused record is named by its file and its member.
        let named = dir.path().join("a\nrecord.jsonl");
        let planted = off.replace("answer", "PLANTED");
        fs::write(&named, &planted).unwrap();
        let out = dir.path().join("again.json");
        let refused = score_into(dir.path(), &out).unwrap_err().to_string();
        let fault = parse_comparison_record(&planted).unwrap_err();
        assert_eq!(refused, format!("{named:?}: {fault}"));
        assert_eq!(fault.member.as_deref(), Some("PLANTED"));
        assert!(!refused.contains('\n'), "{refused}");
        assert!(!out.exists());
        // A refused manifest is named by its file and its member.
        let manifest_path = dir.path().join("manifest.json");
        let planted = manifest.replacen(r#""abstain": "unknown""#, r#""abstain": " ""#, 1);
        fs::write(&manifest_path, &planted).unwrap();
        let refused = score_into(dir.path(), &out).unwrap_err().to_string();
        let fault = parse_comparison_manifest(&planted).unwrap_err();
        assert_eq!(refused, format!("{manifest_path:?}: {fault}"));
        assert_eq!(fault.member.as_deref(), Some("abstain"));
        assert!(!out.exists());
    }
}
