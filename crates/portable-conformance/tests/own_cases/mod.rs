//! Which of the two tests of planted faults holds a case file of version 2.

use std::path::Path;

/// Whether `references.rs` holds the file with planted faults of its own; `version_2.rs` holds every other.
pub fn holds_in_references(file: &Path) -> bool {
    let name = file.file_stem().unwrap().to_str().unwrap();
    name.starts_with("reference-") || name == "reach-of-a-host-name"
}
