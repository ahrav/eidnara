//! The rounds of one case directory: each round is the whole directory under one change, and its results are held
//! against the results of the directory as it stands, place by place.

use std::fmt::Write as _;
use std::path::Path;

use portable_conformance::{Case, CaseResult, Report, load_cases};

use super::order::pairs;
use super::variant::variant;
use super::{Change, Naming, Role};

/// One round's cases: at each place the variant, or the case as it stands where the change found nothing to change or
/// the loader's check refuses the variant.
pub struct Round {
    pub label: String,
    pub cases: Vec<Case>,
    pub applied: Vec<bool>,
    /// Each variant that `Case::check` refused, by its case's name, with the reason.
    pub refused: Vec<(String, String)>,
}

/// Every change that this module makes of these cases, the control first.
pub fn changes(cases: &[Case]) -> Vec<Change> {
    let roles = [
        Role::Workspace,
        Role::Memory,
        Role::Gateway,
        Role::Principal,
        Role::HostSession,
        Role::Directory,
        Role::Call,
        Role::Alias,
        Role::WriteId,
    ];
    let mut all = vec![Change::Control];
    for role in roles {
        all.extend([Naming::Suffix, Naming::Reversed].map(|naming| Change::Rename(role, naming)));
    }
    all.extend([Change::FrameEarly, Change::FrameLate, Change::QueryCase]);
    let most = cases.iter().map(|case| pairs(case).len()).max();
    all.extend((0..most.unwrap_or(0)).map(Change::Swap));
    all.extend([Change::StutterSame, Change::StutterEqual]);
    all.extend([
        Change::BindOrder,
        Change::FindOrder,
        Change::Deadlines,
        Change::FrameBound,
    ]);
    all.extend([Change::TwinEarly, Change::TwinLate]);
    all.extend([
        Change::QuerySpaces,
        Change::QueryRepeat,
        Change::QueryWords,
        Change::TextCase,
    ]);
    let most = cases.iter().map(super::noop::most).max().unwrap_or(0);
    all.extend((0..most).map(Change::Rebind));
    all.extend((0..most).map(Change::Restart));
    all.extend(roles.map(|role| Change::Rename(role, Naming::Nested)));
    all.push(Change::TwinAhead);
    all.extend((0..most).map(Change::SecondBinding));
    all.extend((0..most).map(Change::SecondSession));
    all
}

pub fn round(originals: &[Case], change: Change) -> Round {
    let mut made = Round {
        label: change.label(),
        cases: Vec::new(),
        applied: Vec::new(),
        refused: Vec::new(),
    };
    for case in originals {
        let varied = variant(case, change).filter(|varied| match varied.check() {
            Ok(()) => true,
            Err(reason) => {
                made.refused.push((case.name.clone(), reason));
                false
            }
        });
        made.applied.push(varied.is_some());
        made.cases.push(varied.unwrap_or_else(|| case.clone()));
    }
    made
}

/// Writes the round's cases as case files under the names of the originals' files and reads them back through the
/// loader, so that each variant is run as a file that the loader took.
pub fn through_the_loader(round: &Round, files: &[String], dir: &Path) -> Vec<Case> {
    std::fs::create_dir_all(dir).expect("the round's directory");
    for (file, case) in files.iter().zip(&round.cases) {
        let text = serde_json::to_string_pretty(case).expect("a case encodes");
        std::fs::write(dir.join(file), text + "\n").expect("a case file");
    }
    let loaded = load_cases(dir).unwrap_or_else(|refused| panic!("{}: {refused}", round.label));
    assert_eq!(loaded, round.cases, "{}", round.label);
    loaded
}

fn word(result: &CaseResult) -> String {
    serde_json::to_string(result).expect("a result encodes")
}

/// The lines of one round against the base: one `round` line of counts, one `refused` line a variant that the loader's
/// check refused, and one `turn` line a place whose result is not the base's.
pub fn lines(tag: &str, round: &Round, base: &Report, varied: &Report, seconds: f64) -> String {
    let mut out = String::new();
    let applied = round.applied.iter().filter(|applied| **applied).count();
    let passes = |at: &usize| round.applied[*at] && base.cases[*at].result == CaseResult::Pass;
    let of_passing = (0..base.cases.len()).filter(passes).count();
    let mut turned = 0;
    for (at, (was, is)) in base.cases.iter().zip(&varied.cases).enumerate() {
        if was.result != is.result {
            turned += usize::from(round.applied[at]);
            let (was, is) = (word(&was.result), word(&is.result));
            let applied = round.applied[at];
            let name = &base.cases[at].name;
            let _ = writeln!(
                out,
                "turn\t{tag}\t{}\tapplied={applied}\t{at}\t{name}\t{was}\t{is}",
                round.label
            );
        }
    }
    for (name, reason) in &round.refused {
        let _ = writeln!(out, "refused\t{tag}\t{}\t{name}\t{reason}", round.label);
    }
    let count =
        |of: fn(&CaseResult) -> bool| varied.cases.iter().filter(|it| of(&it.result)).count();
    let pass = count(|result| matches!(result, CaseResult::Pass));
    let fail = count(|result| matches!(result, CaseResult::Fail { .. }));
    let _ = writeln!(
        out,
        "round\t{tag}\t{}\tcases={}\tapplied={applied}\tof_passing={of_passing}\trefused={}\tkept={}\tturned={turned}\tpass={pass}\tfail={fail}\tnot_served={}\tbuild={}\tbound={:?}\tseconds={seconds:.1}",
        round.label,
        varied.cases.len(),
        round.refused.len(),
        applied - turned,
        varied.cases.len() - pass - fail,
        varied.build,
        varied.bound_versions,
    );
    out
}
