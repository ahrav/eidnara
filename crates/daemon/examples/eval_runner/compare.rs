//! The shell that scores a comparison run: it reads a run's directory, a labels file and an
//! optional thresholds file, and writes one file of scores.

use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::Path;

use eval_core::{
    ScoreRefused, parse_comparison_labels, parse_comparison_manifest, parse_comparison_record,
    parse_comparison_thresholds, score_comparison,
};
use serde_json::{Value, json};

use super::campaign::{parse_flags_with_optional, sha256_hex};
use super::stale::publish;

pub const USAGE: &str =
    "compare-score --run <dir> --labels <file> [--thresholds <file>] --out <file>";

fn refused(path: &Path, error: impl Display) -> io::Error {
    io::Error::other(format!("{path:?}: {error}"))
}

fn read<T, E: Display>(path: &Path, parse: fn(&str) -> Result<T, E>) -> io::Result<T> {
    let text = fs::read_to_string(path).map_err(|error| refused(path, error))?;
    parse(&text).map_err(|error| refused(path, error))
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
    let paths = fs::read_dir(run)?.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = paths.collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| path.extension() == Some(OsStr::new("jsonl")));
    paths.sort();
    let records = paths.iter().map(|path| read(path, parse_comparison_record));
    let records = records.collect::<io::Result<Vec<_>>>()?;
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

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
