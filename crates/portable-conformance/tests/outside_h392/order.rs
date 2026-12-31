//! Two neighbouring steps that are independent, and the swap of one such pair.
//!
//! A case file is one order of its steps. The contract makes Bind, Find and Read read-only, gives each gateway a binding
//! of its own, and has a `reach` and an `end` change their own binding alone, so two neighbouring calls on two different
//! gateways, neither of which sends the other's handle or is compared with the other by name, stand in either order; and
//! so do two neighbouring workspace statements, which declare and write nothing.

use portable_conformance::{Case, Step};

/// The gateway of a call that changes no record and sends its own gateway's handle, and the names by which it is compared.
struct Call<'a> {
    gateway: &'a str,
    name: Option<&'a String>,
    compared_with: Vec<&'a String>,
}

fn plain(gateway: &str) -> Call<'_> {
    Call {
        gateway,
        name: None,
        compared_with: Vec::new(),
    }
}

fn call(step: &Step) -> Option<Call<'_>> {
    match step {
        Step::Bind(bind) => Some(plain(&bind.gateway)),
        Step::Close(close) => Some(plain(&close.gateway)),
        Step::Reach(reach) if reach.handle_of.is_none() => Some(plain(&reach.gateway)),
        Step::End(end) if end.handle_of.is_none() => Some(plain(&end.gateway)),
        Step::Find(find) if find.handle_of.is_none() => Some(Call {
            gateway: &find.gateway,
            name: find.name.as_ref(),
            compared_with: (find.expect.equal_to.iter())
                .chain(&find.expect.prefix_of)
                .collect(),
        }),
        Step::Read(read) if read.handle_of.is_none() => Some(Call {
            gateway: &read.gateway,
            name: read.name.as_ref(),
            compared_with: read.expect.equal_to.iter().collect(),
        }),
        _ => None,
    }
}

fn independent(first: &Step, second: &Step) -> bool {
    if let (Step::Workspace(_), Step::Workspace(_)) = (first, second) {
        return true;
    }
    let (Some(first), Some(second)) = (call(first), call(second)) else {
        return false;
    };
    let linked = first
        .name
        .is_some_and(|name| second.compared_with.contains(&name));
    first.gateway != second.gateway && !linked
}

/// The index of the first step of each pair of neighbouring independent steps, in the file's order.
pub fn pairs(case: &Case) -> Vec<usize> {
    (0..case.steps.len().saturating_sub(1))
        .filter(|&at| independent(&case.steps[at], &case.steps[at + 1]))
        .collect()
}

/// The case with its n-th such pair swapped, where it has one.
pub fn swapped(case: &Case, nth: usize) -> Option<Case> {
    let at = *pairs(case).get(nth)?;
    let mut case = case.clone();
    case.steps.swap(at, at + 1);
    Some(case)
}
