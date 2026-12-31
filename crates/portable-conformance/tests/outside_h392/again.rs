//! A Find or a Read sent once more behind itself: the contract makes both read-only, and within one build equal records
//! ranked, query and limit give equal results in equal order.

use portable_conformance::{Case, FindExpect, ReadExpect, Step};

/// The step and its copy. The copy has no name and the step's own expectation; or, `equal`, it is held to the step's
/// answer alone, in every member but the request id, and the step takes a name where it has none.
fn again(step: &Step, equal: bool, at: usize) -> Option<(Step, Step)> {
    match step {
        Step::Find(find) => {
            let (mut first, mut copy) = (find.clone(), find.clone());
            copy.name = None;
            if equal {
                let name = first.name.get_or_insert_with(|| format!("h392-find-{at}"));
                copy.expect = FindExpect {
                    equal_to: Some(name.clone()),
                    ..FindExpect::default()
                };
            }
            Some((Step::Find(first), Step::Find(copy)))
        }
        Step::Read(read) => {
            let (mut first, mut copy) = (read.clone(), read.clone());
            copy.name = None;
            if equal {
                let name = first.name.get_or_insert_with(|| format!("h392-read-{at}"));
                copy.expect = ReadExpect {
                    equal_to: Some(name.clone()),
                    ..ReadExpect::default()
                };
            }
            Some((Step::Read(first), Step::Read(copy)))
        }
        _ => None,
    }
}

/// The case with each Find and Read sent once more, but those whose copy the loader's check refuses.
pub fn stuttered(case: &Case, equal: bool) -> Option<Case> {
    let mut varied = case.clone();
    let mut added = 0;
    let mut at = 0;
    while at < varied.steps.len() {
        if let Some((first, copy)) = again(&varied.steps[at], equal, at) {
            let mut tried = varied.clone();
            tried.steps[at] = first;
            tried.steps.insert(at + 1, copy);
            if tried.check().is_ok() {
                varied = tried;
                added += 1;
                at += 1;
            }
        }
        at += 1;
    }
    (added > 0).then_some(varied)
}
