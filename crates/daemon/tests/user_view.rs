//! The view of a home that `eidnara-host view` makes, on the kernel of a machine with root.

#![cfg(target_os = "linux")]

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, chown, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use rustix::mount::{UnmountFlags, unmount};

/// Unmounts the view ahead of the directory that holds it.
struct Made(PathBuf);

impl Drop for Made {
    fn drop(&mut self) {
        let _ = unmount(&self.0, UnmountFlags::DETACH);
    }
}

#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn a_view_is_sealed_and_gives_the_persons_files_to_the_daemon_alone() {
    const ANN: (u32, u32) = (61_002, 62_002);
    const DAEMON: (u32, u32) = (61_001, 62_001);
    assert!(rustix::process::geteuid().is_root(), "this test needs root");
    let scratch = tempfile::tempdir().unwrap();
    let (home, place) = (scratch.path().join("home"), scratch.path().join("place"));
    for folder in [&home, &place] {
        std::fs::create_dir(folder).unwrap();
    }
    std::fs::write(home.join("hers"), "text").unwrap();
    std::fs::write(home.join("roots"), "text").unwrap();
    std::fs::set_permissions(home.join("roots"), std::fs::Permissions::from_mode(0o600)).unwrap();
    symlink("/etc/passwd", home.join("link")).unwrap();
    for path in [home.clone(), home.join("hers")] {
        chown(path, Some(ANN.0), Some(ANN.1)).unwrap();
    }
    let view = |from: &str| {
        Command::new(env!("CARGO_BIN_EXE_eidnara-host"))
            .arg("view")
            .args([&home, &place])
            .args([from, &format!("{}:{}", DAEMON.0, DAEMON.1)])
            .output()
            .unwrap()
    };
    assert!(!view("0:0").status.success(), "root is no person");
    assert!(
        !lease::is_sealed(&place),
        "nothing is made for a refused one"
    );
    let made = view(&format!("{}:{}", ANN.0, ANN.1));
    assert!(made.status.success(), "{made:?}");
    let _made = Made(place.clone());

    let owner = |path: &Path| {
        let found = std::fs::symlink_metadata(path).unwrap();
        (found.uid(), found.gid())
    };
    assert!(lease::is_sealed(&place));
    assert_eq!(owner(&place.join("hers")), DAEMON);
    assert_eq!(owner(&home.join("hers")), ANN, "the home is as it was");
    // A user whom the view does not know owns nothing in it that the daemon could open as its own.
    assert_eq!(owner(&place.join("roots")).0, lease::OVERFLOW_ID);
    assert!(
        std::fs::read(place.join("link")).is_err(),
        "no link is followed"
    );
    assert!(
        std::fs::write(place.join("new"), "").is_err(),
        "nothing is written"
    );
}
