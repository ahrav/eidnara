//! The release's files that state a caution or hide a memory, which no provider over the product is sent, run through
//! the gateway library over the fixture daemon. A prototype of an outside seat (h335, explore, fields): the test is
//! ignored and holds nothing; it writes each file's result on the library beside its result on the scripted provider.
//!
//! The suite sends a caution or a hide only once a Bind answer lists Find on the cautioned source, which the library's
//! does not. `Listing` of `shared_case_matrix/listing.rs` adds that entry to each bound answer. The library's provider
//! states a caution as the events `mark_stale` and `mark_disputed` of `kernel.commit`, and a hide as `contradict`.

use portable_conformance::{Case, ScriptedProvider, fixtures_dir, load_cases, run};
use serde_json::{Value, json};

use super::conformance::Library;
use super::listing::Listing;

/// The release's files that no provider over the product is sent for want of the cautioned source.
const FILES: [&str; 4] = [
    "hide.json",
    "host-records-beside-hidden.json",
    "label-cautioned.json",
    "shared-case-3-fresh-run-behind-a-hide.json",
];

#[test]
#[ignore = "a measurement of a prototype, which holds nothing"]
fn the_files_of_a_caution_and_a_hide_run_through_the_library() {
    let named = |file: &str| -> String {
        let text = std::fs::read_to_string(fixtures_dir().join(file)).expect("a case file");
        let case: Value = serde_json::from_str(&text).expect("a case");
        case["name"].as_str().expect("a case name").to_owned()
    };
    let names = FILES.map(named);
    let cases: Vec<Case> = (load_cases(&fixtures_dir()).expect("the case files load"))
        .into_iter()
        .filter(|case| names.contains(&case.name))
        .collect();
    assert_eq!(cases.len(), FILES.len());
    let scripted = run(&mut ScriptedProvider::new(), &cases, "unserved-files");
    let library = run(&mut Listing(Library::new()), &cases, "unserved-files");
    let plain = run(&mut Library::new(), &cases, "unserved-files");
    let mut rows = String::new();
    for (at, case) in cases.iter().enumerate() {
        let file = FILES.iter().find(|file| named(file) == case.name);
        let row = json!({
            "file": file, "scripted": scripted.cases[at].result,
            "library_as_it_stands": plain.cases[at].result,
            "library_sent_the_statements": library.cases[at].result,
        });
        println!("{row}");
        rows.push_str(&format!("{row}\n"));
    }
    if let Some(out) = std::env::var_os("SHARED_CASE_MATRIX_OUT") {
        let file = std::path::Path::new(&out).join("unserved-files.jsonl");
        std::fs::write(file, rows).expect("the rows are written");
    }
    // Further case files of the caller's, such as a changed copy of one of the four, on the same two providers.
    if let Some(extra) = std::env::var_os("SHARED_CASE_MATRIX_EXTRA") {
        let cases = load_cases(std::path::Path::new(&extra)).expect("the further files load");
        let scripted = run(&mut ScriptedProvider::new(), &cases, "unserved-files");
        let library = run(&mut Listing(Library::new()), &cases, "unserved-files");
        for (at, case) in cases.iter().enumerate() {
            let row = json!({
                "case": case.name, "scripted": scripted.cases[at].result,
                "library_sent_the_statements": library.cases[at].result,
            });
            println!("{row}");
        }
    }
}
