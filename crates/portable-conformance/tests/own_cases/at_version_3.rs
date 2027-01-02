//! Version 2's cases under version 3, which the daemon's tests of the gateway and of the build read too.

use portable_conformance::{BindExpect, Case, Step};

/// The files of version 2 that name `host_references`, which is an alias there and the contract's own under version 3.
pub const OF_THE_ALIAS: [&str; 2] = ["reach-of-a-host-name", "write-of-a-reference"];

/// The case with each Bind offering version 3 in the place of 2. Version 3 is version 2 with a source beside it, so a case
/// that does not name the source has the same result under both.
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
