//! Version 2's cases under version 3, which the daemon's tests of the gateway and of the build read too.

use portable_conformance::{BindExpect, Case, Step};

/// The files of version 2 that version 3 answers otherwise: two name `host_references`, which is an alias there and the
/// contract's own under version 3, one writes a category of white space alone, which version 3 refuses, and one hands in
/// a part with a `source` and, behind a `reach`, one of the assistant with none, of which version 3 takes the first and
/// refuses the second.
pub const ANSWERED_OTHERWISE: [&str; 4] = [
    "reach-of-a-host-name",
    "write-of-a-reference",
    "write-of-a-category-of-white-space",
    "capture-behind-a-reach",
];

/// The case with each Bind offering version 3 in the place of 2. Version 3 is version 2 with what it adds, so a case of no
/// file in [`ANSWERED_OTHERWISE`] has the same result under both.
pub fn at_version_3(mut case: Case) -> Case {
    for step in &mut case.steps {
        let Step::Bind(bind) = step else {
            continue;
        };
        for offered in bind.versions.iter_mut().filter(|offered| **offered == 2) {
            *offered = 3;
        }
        if let BindExpect::Bound {
            version: Some(bound),
            ..
        } = &mut bind.expect
            && *bound == 2
        {
            *bound = 3;
        }
    }
    case
}
