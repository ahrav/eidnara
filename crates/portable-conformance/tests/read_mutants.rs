//! Every one-edit mutant of a Read of the release case files that the check admits passes on the scripted
//! provider. A Read's answer rests on no text of a memory, so a mutant that loads and fails states an answer that
//! no provider gives: the test fails while the check admits one (ticket #1463), and prints the first of them.
//!
//! The edits, each of one Read step: its key set to the unwritten key and to the first, the latest and the
//! revision-ahead pair of each memory put ahead of it; its gateway set to each gateway of the file; its expectation
//! set to `missing`, and to `content` and `changed` of its key's memory; and its expectation set to equal each
//! Read named ahead of it. No edit states `unavailable` or `denied`, which a provider can answer where the
//! scripted one does not: behind a client a provider that answers late gives the first, and one that does not
//! serve Read on the source gives the second, since a Read that expects `denied` adds no need to its case.

use std::collections::BTreeSet;

use portable_conformance::{Case, CaseResult, ScriptedProvider, fixtures_dir, run};
use serde_json::{Value, json};

/// The mutants of the Read at `at`: what was edited, and the case's steps with the edit.
fn mutants(steps: &[Value], at: usize) -> Vec<(String, Vec<Value>)> {
    let ahead = &steps[..at];
    let puts = ahead.iter().filter_map(|step| step.pointer("/put/memory"));
    let memories: Vec<&Value> = puts.collect();
    let named = |call: &str| {
        let names = ahead.iter().filter_map(move |step| step[call].get("name"));
        names.cloned().collect::<Vec<Value>>()
    };
    let gateways: BTreeSet<&str> = steps
        .iter()
        .filter_map(|step| {
            ["bind", "find", "read"]
                .iter()
                .find_map(|call| step[*call]["gateway"].as_str())
        })
        .collect();
    let mut edits: Vec<(String, &str, Value)> =
        vec![("the unwritten key".into(), "key", json!("unwritten"))];
    for memory in &memories {
        for pair in ["first", "latest", "ahead"] {
            edits.push((
                format!("the {pair} pair of {memory}"),
                "key",
                json!({pair: memory}),
            ));
        }
    }
    for gateway in gateways {
        edits.push((format!("the gateway {gateway}"), "gateway", json!(gateway)));
    }
    edits.push((
        "expects missing".into(),
        "expect",
        json!({"outcome": "missing"}),
    ));
    let key = &steps[at]["read"]["key"];
    if let Some(memory) = ["first", "latest", "ahead"]
        .iter()
        .find_map(|pair| key.get(*pair))
    {
        for word in ["content", "changed"] {
            let expect = json!({"outcome": word, "memory": memory});
            edits.push((format!("expects {word} of {memory}"), "expect", expect));
        }
    }
    for name in named("read") {
        edits.push((
            format!("equals the Read {name}"),
            "expect",
            json!({"equal_to": name}),
        ));
    }
    let mutant = |(edit, member, value): (String, &str, Value)| {
        let mut steps = steps.to_vec();
        steps[at]["read"][member] = value;
        (edit, steps)
    };
    edits.into_iter().map(mutant).collect()
}

#[test]
fn each_mutant_of_a_read_that_the_check_admits_passes_on_the_scripted_provider() {
    let mut files: Vec<_> = std::fs::read_dir(fixtures_dir())
        .expect("the release case files")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    let (mut admitted, mut failed) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a case file");
        let seed: Value = serde_json::from_str(&text).expect("a case file's JSON");
        let steps = seed["steps"].as_array().expect("the steps");
        let reads = (0..steps.len()).filter(|&at| steps[at].get("read").is_some());
        for (at, (edit, steps)) in
            reads.flat_map(|at| mutants(steps, at).into_iter().map(move |m| (at, m)))
        {
            let mut mutant = seed.clone();
            mutant["steps"] = Value::Array(steps);
            let Ok(case) = serde_json::from_value::<Case>(mutant) else {
                continue;
            };
            if case.check().is_err() {
                continue;
            }
            admitted += 1;
            let report = run(
                &mut ScriptedProvider::new(),
                std::slice::from_ref(&case),
                "",
            );
            if let CaseResult::Fail { step, reason } = &report.cases[0].result {
                let name = file
                    .file_name()
                    .expect("a file name")
                    .to_string_lossy()
                    .into_owned();
                failed.push(format!(
                    "{name}, the Read at step {at}, {edit}: fails at step {step:?}: {reason}"
                ));
            }
        }
    }
    assert!(admitted >= 700, "the check admits {admitted} mutants");
    let first: Vec<&str> = failed.iter().take(12).map(String::as_str).collect();
    assert!(
        failed.is_empty(),
        "{} of the {admitted} mutants the check admits fail; the first:\n{}",
        failed.len(),
        first.join("\n")
    );
}
