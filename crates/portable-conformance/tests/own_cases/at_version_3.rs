//! Version 2's cases under version 3, which the daemon's tests of the gateway and of the build read too.

use std::collections::HashSet;

use portable_conformance::{BindExpect, CaptureCallForm, Case, Step};
use serde_json::json;

/// The files of version 2 that version 3 answers otherwise: two name `host_references`, which is an alias there and the
/// contract's own under version 3, one writes a category of white space alone, which version 3 refuses, one hands in
/// a part with a `source` and, behind a `reach`, one of the assistant with none, of which version 3 takes the first and
/// refuses the second, and one a part that states when it was said, as each part of version 3 does.
pub const ANSWERED_OTHERWISE: [&str; 5] = [
    "reach-of-a-host-name",
    "write-of-a-reference",
    "write-of-a-category-of-white-space",
    "capture-behind-a-reach",
    "capture-with-the-time-of-a-part",
];

/// The case with each Bind offering version 3 in the place of 2, and each part of an `offer` behind one stating the last time
/// of the contract's range. Version 3 is version 2 with what it adds, so a case of no
/// file in [`ANSWERED_OTHERWISE`] has the same result under both.
pub fn at_version_3(mut case: Case) -> Case {
    let mut of_version_3 = HashSet::new();
    for step in &mut case.steps {
        if let Step::Capture(capture) = step
            && let CaptureCallForm::Offer { parts } = &mut capture.form
            && of_version_3.contains(&capture.gateway)
        {
            for part in parts {
                part.insert("said_at_ms".to_owned(), json!(9_007_199_254_740_991_u64));
            }
        }
        let Step::Bind(bind) = step else {
            continue;
        };
        for offered in bind.versions.iter_mut().filter(|offered| **offered == 2) {
            *offered = 3;
            of_version_3.insert(bind.gateway.clone());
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
