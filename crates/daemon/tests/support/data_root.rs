//! The search of a data root's files for a text that a test looks for or looks to be absent.

use std::path::{Path, PathBuf};

/// The regular files under `root`, in the order of their paths. A link among the entries fails, since its target is
/// not searched.
pub fn files(root: &Path) -> Vec<PathBuf> {
    fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).expect("a directory of the data root") {
            let entry = entry.expect("a directory entry");
            let kind = entry.file_type().expect("the entry's kind");
            if kind.is_dir() {
                walk(&entry.path(), files);
            } else if kind.is_file() {
                files.push(entry.path());
            } else {
                assert!(!kind.is_symlink(), "{:?} is a link", entry.path());
            }
        }
    }
    let mut files = Vec::new();
    walk(root, &mut files);
    files.sort();
    files
}

/// The regular files under `root` in the order of [`files`], each by its path below the root with its bytes. A daemon
/// may run meanwhile, so a file that is gone by its read is passed over; any other failure to read fails.
pub fn contents(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut contents = Vec::new();
    for file in files(root) {
        let bytes = match std::fs::read(&file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => panic!("{} was not read: {error}", file.display()),
        };
        let below = file.strip_prefix(root).expect("below the root");
        contents.push((below.to_string_lossy().into_owned(), bytes));
    }
    contents
}

/// For each of `needles`, the files of [`contents`] that hold its bytes, by their paths below the root.
pub fn holding(root: &Path, needles: &[&str]) -> Vec<Vec<String>> {
    let mut holding = vec![Vec::new(); needles.len()];
    for (below, bytes) in contents(root) {
        for (holding, needle) in holding.iter_mut().zip(needles) {
            if (bytes.windows(needle.len())).any(|window| window == needle.as_bytes()) {
                holding.push(below.clone());
            }
        }
    }
    holding
}
