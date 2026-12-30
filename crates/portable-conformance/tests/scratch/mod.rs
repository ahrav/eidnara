//! A test's own directory in the shared temporary directory.

use std::path::PathBuf;

/// A scratch directory of the test's own, which the test removes. A name that is taken is passed over, and what stands
/// there is left alone: another run on a shared temporary directory can have this process's id.
pub fn scratch(name: &str) -> PathBuf {
    let mut private = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    let free = |place: u32| {
        let path = std::env::temp_dir().join(format!("{name}-{}-{place}", std::process::id()));
        match private.create(&path) {
            Ok(()) => Some(path),
            Err(taken) if taken.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(error) => panic!("a scratch directory: {error}"),
        }
    };
    (0..).find_map(free).expect("a free name")
}
