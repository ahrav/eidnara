//! The directory in another order of its cases, and each shared-case file alone.
//!
//! The suite numbers a run's cases by their place and sends the number in each workspace id, and a provider over a
//! build counts the run's puts in the names it seeds them under, so the place of a case in its run is one more choice
//! that the contract does not weigh.

use std::path::Path;
use std::time::Instant;

use portable_conformance::{Case, Report};

use super::drive::{RunOn, keep};
use super::rounds::{Round, changes, lines};

pub struct Places<'a> {
    pub tag: &'a str,
    pub files: &'a [String],
    pub originals: &'a [Case],
    pub base: &'a Report,
    pub out: &'a Path,
}

impl Places<'_> {
    /// Runs the cases at `order` and lays each result at its case's place in the base, for the comparison.
    fn one(&self, label: &str, order: &[usize], run_on: &mut RunOn, text: &mut String) {
        let cases: Vec<Case> = (order.iter())
            .map(|&at| self.originals[at].clone())
            .collect();
        let began = Instant::now();
        let ran = run_on(label, &cases);
        let seconds = began.elapsed().as_secs_f64();
        let mut varied = self.base.clone();
        let mut applied = vec![false; self.originals.len()];
        for (place, &at) in order.iter().enumerate() {
            varied.cases[at] = ran.cases[place].clone();
            applied[at] = true;
        }
        varied.build.clone_from(&ran.build);
        varied.bound_versions.clone_from(&ran.bound_versions);
        let made = Round {
            label: label.to_owned(),
            cases: self.originals.to_vec(),
            applied,
            refused: Vec::new(),
        };
        *text += &lines(self.tag, &made, self.base, &varied, seconds);
        keep(self.out, self.tag, label, &ran);
    }

    /// The round `reversed` and one round `alone-<file>` for each shared-case file, each where `chosen` takes it.
    pub fn measure(
        &self,
        chosen: &dyn Fn(usize, &str) -> bool,
        run_on: &mut RunOn,
        text: &mut String,
    ) {
        let first = changes(self.originals).len();
        if chosen(first, "reversed") {
            let order: Vec<usize> = (0..self.originals.len()).rev().collect();
            self.one("reversed", &order, run_on, text);
        }
        for (at, file) in self.files.iter().enumerate() {
            let label = format!("alone-{}", file.trim_end_matches(".json"));
            if file.starts_with("shared-case-") && chosen(first + 1 + at, &label) {
                self.one(&label, &[at], run_on, text);
            }
        }
    }
}
