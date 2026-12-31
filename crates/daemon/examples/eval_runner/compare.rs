//! The shell of a comparison run. One step scores it: it reads a run's directory, a labels file
//! and an optional thresholds file, and writes one file of scores. The other reports it, from a
//! run's directory and its scores.

use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use eval_core::{
    ComparisonHead, ComparisonRecord, ReportedRun, ScoreRefused, cell_agreement,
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

fn refused(path: &Path, error: impl Display) -> io::Error {
    io::Error::other(format!("{path:?}: {error}"))
}

fn read<T, E: Display>(path: &Path, parse: fn(&str) -> Result<T, E>) -> io::Result<T> {
    let text = fs::read_to_string(path).map_err(|error| refused(path, error))?;
    parse(&text).map_err(|error| refused(path, error))
}

/// Reads the files of `dir` that end in `extension`, in the order of their names, each with its
/// path.
fn read_named<T, E: Display>(
    dir: &Path,
    extension: &str,
    parse: fn(&str) -> Result<T, E>,
) -> io::Result<Vec<(PathBuf, T)>> {
    let entries = fs::read_dir(dir).map_err(|error| refused(dir, error))?;
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = paths.collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| path.extension() == Some(OsStr::new(extension)));
    paths.sort();
    let read = paths
        .into_iter()
        .map(|path| read(&path, parse).map(|read| (path, read)));
    read.collect()
}

/// [`read_named`] without the paths.
fn read_all<T, E: Display>(
    dir: &Path,
    extension: &str,
    parse: fn(&str) -> Result<T, E>,
) -> io::Result<Vec<T>> {
    let named = read_named(dir, extension, parse)?;
    Ok(named.into_iter().map(|(_, read)| read).collect())
}

/// A record with the path of its file.
type Named = (PathBuf, ComparisonRecord);

/// The end of the line of a refusal that is about records, which names their files. For a record
/// that the manifest did not ask for or that stands twice: each file of that arm. For two records
/// of a cell that disagree: the one record that agrees with no other of its cell where there are
/// three or more, else the first two by name that disagree so; and the cell.
fn files_at_fault(named: &[Named], error: &ScoreRefused) -> String {
    let name = |path: &Path| format!("{:?}", path.file_name().unwrap_or_default());
    match error {
        ScoreRefused::Labels { .. } => String::new(),
        ScoreRefused::Record(workflow, of) => {
            let is_of = |head: &ComparisonHead| {
                (&head.workflow, &head.harness, head.age, head.means)
                    == (workflow, &of.harness, of.age, of.means)
            };
            let held = named.iter().filter(|(_, record)| is_of(&record.head));
            let held: Vec<String> = held.map(|(path, _)| name(path)).collect();
            match &held[..] {
                [one] => format!(": the manifest does not ask for the arm of {one}"),
                _ => format!(": {} are records of one arm", held.join(" and ")),
            }
        }
        ScoreRefused::Cell(fault) => {
            let cell =
                |head: &ComparisonHead| (head.harness.clone(), head.workflow.clone(), head.age);
            let disagree = |a: &Named, b: &Named| cell_agreement(&[a.1.clone(), b.1.clone()]).err();
            for (place, first) in named.iter().enumerate() {
                let of = cell(&first.1.head);
                let is_in = |(_, record): &&Named| cell(&record.head) == of;
                if named[..place].iter().any(|at| is_in(&at)) {
                    continue;
                }
                let held: Vec<&Named> = named.iter().filter(is_in).collect();
                let same_fault = |other: &&&Named| disagree(first, other).as_ref() == Some(fault);
                let Some(other) = held[1..].iter().find(same_fault) else {
                    continue;
                };
                let alone = |at: &&&Named| {
                    let mut others = held.iter().filter(|other| !std::ptr::eq(**other, **at));
                    others.all(|other| disagree(at, other).is_some())
                };
                let odd: Vec<&&Named> = held.iter().filter(alone).collect();
                let (harness, workflow, age) = of;
                let age = json!(age);
                let age = age.as_str().unwrap_or_default();
                let place = format!("of the cell {harness}, {workflow}, {age}");
                return match &odd[..] {
                    [one] if held.len() > 2 => format!(
                        ": {} differs from the {} other records {place}",
                        name(&one.0),
                        held.len() - 1
                    ),
                    _ => format!(": {} and {} {place}", name(&first.0), name(&other.0)),
                };
            }
            String::new()
        }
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
    let named = read_named(run, "jsonl", parse_comparison_record)?;
    let records = named.iter().map(|(_, record)| record.clone()).collect();
    let scores = score_comparison(&manifest, records, &labels, thresholds.as_ref());
    let scores = scores.map_err(|error| match error {
        ScoreRefused::Labels { .. } => refused(labels_path, format!("{error} beside {run:?}")),
        _ => refused(run, format!("{error}{}", files_at_fault(&named, &error))),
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
    let reported = report_comparison(&ReportedRun {
        manifest: read(&manifest, parse_comparison_manifest)?,
        records: read_all(&records, "jsonl", parse_comparison_record)?,
        scores: read(scores, parse_comparison_scores)?,
        isolation: if isolation.try_exists()? {
            read_all(&isolation, "json", parse_isolation_record)?
        } else {
            Vec::new()
        },
        faults: (faults.try_exists()?)
            .then(|| read(&faults, parse_fault_registry))
            .transpose()?,
    });
    let reported = reported.map_err(|error| refused(run, format!("{error} beside {scores:?}")))?;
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
        Err(causes) => ("no_gate", json!(causes)),
    };
    let report = write("report.md", reported.text.as_bytes())?;
    Ok(json!({ "report": report, name: gate }))
}

#[cfg(test)]
mod tests {
    use eval_core::{CellDisagreement, ReportRefused};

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
    }

    /// Outside seat h436's test. Rejects a line that names the directory alone, one that names the
    /// first two records of the cell by name where a third is the one that differs, and one that
    /// tells a record that stands twice as it tells one that the manifest did not ask for.
    #[test]
    fn a_refusal_over_records_names_their_files_and_their_cell() {
        let dir = tempfile::tempdir().unwrap();
        let from = |name| fs::read_to_string(format!("{TESTDATA}run-invented/{name}")).unwrap();
        let (manifest, record) = (from("manifest.json"), from("records.jsonl"));
        let fresh = record.clone();
        let record = record.replacen(r#""age":"fresh""#, r#""age":"aged""#, 1);
        let off = record.replacen(r#""means":"eidnara""#, r#""means":"eidnara_off""#, 1);
        // The keyed lookup's record of the same cell: a log's upkeep in each row, and another model.
        let keyed = record.replacen(r#""means":"eidnara""#, r#""means":"keyed""#, 1);
        let keyed = keyed.replacen(r#""digest":"d4"#, r#""digest":"ee"#, 1);
        let (head, rows) = keyed.split_once('\n').unwrap();
        let logged = |row: &str| {
            let (ahead, _) = row.split_once(r#""upkeep":"#).unwrap();
            format!("{ahead}\"upkeep\":{{\"log\":{{\"bytes\":500}}}}}}\n")
        };
        let keyed = head.to_string() + "\n" + &rows.lines().map(logged).collect::<String>();
        let write = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
        let out = dir.path().join("scores.json");
        let refused = || score_into(dir.path(), &out).unwrap_err().to_string();
        let cell = "of the cell invented-harness, invented-workflow, aged";
        write("manifest.json", &manifest);
        write("a.jsonl", &record);
        write("b.jsonl", &off);
        write("c.jsonl", &keyed);
        let ending = format!(r#": "c.jsonl" differs from the 2 other records {cell}"#);
        assert!(refused().ends_with(&ending), "{}", refused());
        assert!(refused().contains(r#"Cell(Head { member: "model" })"#));

        fs::remove_file(dir.path().join("c.jsonl")).unwrap();
        write("again.jsonl", &record);
        let ending = r#": "a.jsonl" and "again.jsonl" are records of one arm"#;
        assert!(refused().ends_with(ending), "{}", refused());

        fs::remove_file(dir.path().join("again.jsonl")).unwrap();
        let unasked = fresh.replacen(r#""means":"eidnara""#, r#""means":"eidnara_off""#, 1);
        write("fresh-off.jsonl", &unasked);
        let ending = r#": the manifest does not ask for the arm of "fresh-off.jsonl""#;
        assert!(refused().ends_with(ending), "{}", refused());
        assert!(!out.exists());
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
        let files = r#""eidnara.jsonl" and "off.jsonl" of the cell invented-harness, invented-workflow, aged"#;
        assert_eq!(refused, format!("{:?}: {fault}: {files}", dir.path()));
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
