//! The shell that scores a comparison run: it reads a run's directory, a labels file and an
//! optional thresholds file, and writes one file of scores.

use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::Path;

use eval_core::{
    parse_comparison_labels, parse_comparison_manifest, parse_comparison_record,
    parse_comparison_thresholds, score_comparison,
};
use serde_json::{Value, json};

use super::campaign::{parse_flags_with_optional, sha256_hex};
use super::stale::publish;

pub const USAGE: &str =
    "compare-score --run <dir> --labels <file> [--thresholds <file>] --out <file>";

fn refused(path: &Path, error: impl Display) -> io::Error {
    io::Error::other(format!("{}: {error}", path.display()))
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
    let labels = read(Path::new(&values["labels"]), parse_comparison_labels)?;
    let read_bounds = |path: &String| read(Path::new(path), parse_comparison_thresholds);
    let thresholds = values.get("thresholds").map(read_bounds).transpose()?;
    let paths = fs::read_dir(run)?.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = paths.collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| path.extension() == Some(OsStr::new("jsonl")));
    paths.sort();
    let records = paths.iter().map(|path| read(path, parse_comparison_record));
    let records = records.collect::<io::Result<Vec<_>>>()?;
    let scores = score_comparison(&manifest, records, &labels, thresholds.as_ref())
        .map_err(|error| refused(run, error))?;
    let mut bytes = serde_json::to_vec_pretty(&scores)?;
    bytes.push(b'\n');
    let name = out.file_name().and_then(OsStr::to_str);
    let name = name.ok_or_else(|| refused(out, "names no file"))?;
    let written = publish(out.parent().unwrap_or(out), name, &bytes).map_err(io::Error::other)?;
    Ok(json!({ "scores": written, "sha256": sha256_hex(&bytes) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../eval-core/testdata/compare/"
    );

    /// Scores `run` with the invented labels and the arguments of `also`.
    fn score_with(run: &Path, out: &Path, also: &[&str]) -> io::Result<Value> {
        let labels = format!("{TESTDATA}labels.json");
        let (run, out) = (run.to_str().unwrap(), out.to_str().unwrap());
        let args = ["--run", run, "--labels", &labels, "--out", out];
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
        assert!(
            refused.to_string().contains(r#"Some("schema")"#),
            "{refused}"
        );
        assert!(!unwritten.exists());

        // A file that stands is refused and is left as it was, with nothing beside it.
        fs::write(&out, "an earlier scoring").unwrap();
        let refused = score_into(&run, &out).unwrap_err().to_string();
        assert!(refused.contains("scores.json"), "{refused}");
        assert_eq!(fs::read(&out).unwrap(), b"an earlier scoring");
        assert_eq!(fs::read_dir(out.parent().unwrap()).unwrap().count(), 1);
        // The line names the file written also where the path given has a separator at its end.
        let line = score_into(&run, &dir.path().join("made/again.json/")).unwrap();
        assert!(Path::new(line["scores"].as_str().unwrap()).is_file());
        for no_file in ["", ".", "/"] {
            let refused = score_into(&run, Path::new(no_file)).unwrap_err();
            assert!(refused.to_string().contains("names no file"), "{refused}");
        }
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
        fs::write(dir.path().join("manifest.json"), manifest).unwrap();
        fs::write(dir.path().join("eidnara.jsonl"), &record).unwrap();
        let out = dir.path().join("scores.json");
        fs::write(dir.path().join("off.jsonl"), &other_evidence).unwrap();
        let refused = score_into(dir.path(), &out).unwrap_err().to_string();
        assert!(refused.contains(r#"member: "evidence""#), "{refused}");
        assert!(!out.exists());
        // The control: the same two records with the input equal are both scored.
        fs::write(dir.path().join("off.jsonl"), &off).unwrap();
        score_into(dir.path(), &out).unwrap();
        let scores: Value = serde_json::from_slice(&fs::read(&out).unwrap()).unwrap();
        let means = |place: usize| scores["scores"][place]["means"].clone();
        assert_eq!([means(0), means(1)], ["eidnara", "eidnara_off"]);
        // A refused record is named by its file and its member.
        fs::write(
            dir.path().join("off.jsonl"),
            off.replace("answer", "PLANTED"),
        )
        .unwrap();
        let out = dir.path().join("again.json");
        let refused = score_into(dir.path(), &out).unwrap_err().to_string();
        assert!(refused.contains("off.jsonl"), "{refused}");
        assert!(refused.contains(r#"Some("PLANTED")"#), "{refused}");
        assert!(!out.exists());
    }
}
