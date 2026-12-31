//! Outside seat h392 (explore, fields; the source's statement O4.4): the rounds of
//! `crates/portable-conformance/tests/outside_h392/mod.rs` on the scripted provider under each of this file's parent's
//! twelve planted defects, and under none (`Inert`). A round's base is the directory as it stands under the same
//! defect, so a place whose result turns is a defect that a variant shows and its original does not; the reports of the
//! bases, held against the base under no defect, say which defects the files show as they stand. `H392_DEFECT` names
//! one defect to run alone. With no `H392_OUT` the test does nothing. No gate and no lane runs it.

#[allow(dead_code)]
#[path = "../../../portable-conformance/tests/outside_h392/mod.rs"]
mod shared;

use std::path::Path;

use portable_conformance::{Case, Report, run};

use super::{DEFECTS, Defect, Planted};

#[test]
fn h392_rounds_on_the_planted_defects() {
    let Some(out) = shared::var("H392_OUT") else {
        return;
    };
    let (label, dir) = shared::directory_of_the_environment();
    let only = shared::var("H392_DEFECT");
    for defect in DEFECTS.into_iter().chain([Defect::Inert]) {
        let name = format!("{defect:?}");
        if only.as_ref().is_some_and(|only| *only != name) {
            continue;
        }
        let tag = format!("planted-{name}.{label}");
        let mut run_on = |_: &str, cases: &[Case]| -> Report {
            run(&mut Planted::new(defect), cases, shared::HOST_REVISION)
        };
        shared::measure(&tag, &dir, Path::new(&out), &mut run_on);
    }
}
