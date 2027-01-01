//! Which of the three tests of planted faults holds a case file of version 2.

use std::path::Path;

/// A test that holds files with planted faults of its own: `references.rs` or `shared_cases.rs`.
#[derive(Debug, PartialEq, Eq)]
pub enum Holder {
    References,
    SharedCases,
}

/// The test that holds the file with planted faults of its own, or `None` for `version_2.rs`, which holds every other.
pub fn holder(file: &Path) -> Option<Holder> {
    let name = file.file_stem().unwrap().to_str().unwrap();
    if name.starts_with("reference-") || name == "reach-of-a-host-name" {
        Some(Holder::References)
    } else if name.starts_with("shared-case-1-") || name.starts_with("shared-case-4-") {
        Some(Holder::SharedCases)
    } else {
        None
    }
}
