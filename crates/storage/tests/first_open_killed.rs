//! An outside seat's probe (h83, attack, faults): a store's first open through `open_sqlite`, ended at each of
//! its sync calls, and the open that follows.
//!
//! The test ends a child role of this binary at its N-th sync call, for each N the first open reaches, with
//! `strace`'s injection of SIGKILL, and opens the store again. The kill takes no byte: every byte the child
//! wrote stands, as behind a crash of the process. The kernel store's own first open is held to the same in
//! `crates/kernel/tests/kernel_first_open_killed.rs`, where a kill inside a commit under the rollback journal
//! leaves a root that is refused for good.
//!
//! The test needs `strace` on the `PATH`; where it is missing the test fails and says so. Found by the outside
//! seat `outside-attack-faults` (h83) of the portable memory interface campaign; its commands and figures stand
//! in its finding `OUTSIDE-attack-first-open-killed-leaves-a-hot-journal`.

#![cfg(all(feature = "sqlite", target_os = "linux"))]
#![forbid(unsafe_code)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use storage::{Isolation, StorageBackend, StorageDescriptor, open_sqlite};

const ROOT_ENV: &str = "EIDNARA_TEST_STORAGE_FIRST_OPEN_ROOT";
const CHILD_ROLE: &str = "a_process_opens_a_fresh_store_and_ends";

/// The most syncs a first open is given.
const SYNCS: u32 = 96;

fn descriptor(root: &Path) -> StorageDescriptor {
    StorageDescriptor {
        module_id: "test-module".into(),
        storage_namespace: "main".into(),
        isolation: Isolation::Module,
        backend: StorageBackend::Sqlite {
            path: root.join("store.db").to_string_lossy().into_owned(),
        },
    }
}

/// The child role: one first open of the store, on this thread.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_fresh_store_and_ends() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"));
    drop(open_sqlite(&descriptor(&root), "").expect("the first open"));
}

#[test]
fn a_store_whose_first_open_was_killed_at_a_sync_opens_again() {
    let strace = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|directory| directory.join("strace"))
                .find(|candidate| candidate.is_file())
        })
        .expect("the test needs `strace` on the PATH");
    let (mut killed, mut refused) = (Vec::new(), Vec::new());
    for sync in 1..=SYNCS {
        let root =
            std::env::temp_dir().join(format!("storage-first-open-{}-{sync}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let status = Command::new(&strace)
            .args(["-f", "-qq", "-o", "/dev/null", "-e", "signal=none"])
            .args(["-e", "trace=fsync,fdatasync", "-e"])
            .arg(format!("inject=fsync,fdatasync:signal=SIGKILL:when={sync}"))
            .arg(std::env::current_exe().expect("this binary"))
            .args(["--ignored", "--exact", CHILD_ROLE])
            .env(ROOT_ENV, &root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("strace starts");
        if status.success() {
            // The first open made fewer syncs than `sync`, and the child ended by itself.
            let _ = std::fs::remove_dir_all(&root);
            break;
        }
        assert_eq!(
            status.signal(),
            Some(9),
            "the child role under `strace`: {status:?}; `strace` needs leave to trace a child of its own"
        );
        killed.push(sync);
        if let Err(error) = open_sqlite(&descriptor(&root), "") {
            refused.push((sync, error.to_string()));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    assert!(!killed.is_empty(), "no sync of the first open was reached");
    assert!(
        refused.is_empty(),
        "the first open made {} syncs; behind a kill at these the store was refused: {refused:?}",
        killed.len()
    );
}
