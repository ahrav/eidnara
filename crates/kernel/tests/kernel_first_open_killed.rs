//! An outside seat's probe (h83, attack, faults): the kernel store's first open, ended at each of its sync calls,
//! and the open that follows.
//!
//! A first open makes the database in two transactions under a rollback journal, the schema and then the switch
//! to the write-ahead log, before any log exists. A process that ends inside either leaves `kernel.sqlite` with
//! this store's application id beside a hot `kernel.sqlite-journal`. The classification of an existing family
//! opens it read-only, so that a foreign family keeps its bytes, and a read-only connection cannot roll a hot
//! journal back: the open answers `Inconclusive`, nothing ever rolls the journal back, and the root is refused
//! at every later open. The shipped daemon then logs "kernel store open failed ...: kernel store identity could
//! not be established safely" at each start and answers every Find and Read `unavailable`.
//!
//! The test ends a child role of this binary at its N-th sync call, for each N the first open reaches, with
//! `strace`'s injection of SIGKILL, and opens the root again. The kill takes no byte: every byte the child wrote
//! stands, as behind a crash of the process, so the state needs no power cut. At the commit that added this
//! file the test failed and named the syncs behind which the root was refused.
//!
//! The test needs `strace` on the `PATH`; where it is missing the test fails and says so. Found by the outside
//! seat `outside-attack-faults` (h83) of the portable memory interface campaign; its commands and figures stand
//! in its finding `OUTSIDE-attack-first-open-killed-leaves-a-hot-journal`.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use kernel::KernelStore;

const ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_FIRST_OPEN_ROOT";
const CHILD_ROLE: &str = "a_process_opens_a_fresh_root_and_ends";

/// The most syncs a first open is given; the open made 20 at the commit that added this file.
const SYNCS: u32 = 96;

/// The child role: one first open of the root, on this thread.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_fresh_root_and_ends() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"));
    drop(KernelStore::open(&root).expect("the first open"));
}

#[test]
fn a_root_whose_first_open_was_killed_at_a_sync_opens_again() {
    let strace = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|directory| directory.join("strace"))
                .find(|candidate| candidate.is_file())
        })
        .expect("the test needs `strace` on the PATH");
    let (mut killed, mut refused) = (Vec::new(), Vec::new());
    for sync in 1..=SYNCS {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let root = scratch.path().join("kernel");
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
            break;
        }
        assert_eq!(
            status.signal(),
            Some(9),
            "the child role under `strace`: {status:?}; `strace` needs leave to trace a child of its own"
        );
        killed.push(sync);
        if let Err(error) = KernelStore::open(&root) {
            refused.push((sync, error));
        }
    }
    assert!(!killed.is_empty(), "no sync of the first open was reached");
    assert!(
        refused.is_empty(),
        "the first open made {} syncs; behind a kill at these the root was refused: {refused:?}",
        killed.len()
    );
}
