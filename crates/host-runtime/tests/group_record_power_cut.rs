//! An outside seat's probe (h83, attack, faults): the crash-ownership registry of model execution behind a power
//! cut that falls just after a run's record was published.
//!
//! `GroupRecord::record` writes a record under a dot-prefixed name and renames it to its published name, so that
//! a host that crashes leaves no half-written record. A process crash keeps the page cache, and the published
//! record is whole. Where no sync of the bytes comes ahead of that rename, a power cut takes them, while the
//! rename stands once any later sync on the volume has committed it: the record is then a published name with no
//! bytes. Its boot line is gone with its bytes, so the sweep of the next boot could not tell that the record names
//! no process of this boot, read it as a same-boot record it cannot interpret, and retained it; the retained record
//! failed `ModelExecutionComponent::initialize`, and the daemon did not start, at that start and at every later one.
//!
//! This host gives no way to cut power or to change the boot id, so the test builds the state from the
//! publishing host's own record: a child role of this binary publishes one record under `strace`, which writes
//! each of its write and sync calls; the recorded group's leader is ended, as a cut ends every process; and where
//! no sync call names the record under either of its names, the record is left with no bytes. The sweep must then
//! complete and retire the record. The control is the same steps with no byte taken, which is a host that was
//! killed. At the commit that added this file the test failed with "a same-boot registry record could not be
//! interpreted; it is retained".
//!
//! A change that makes the record durable before its rename passes the test as it stands. The test also asks that
//! the last call on the record under its temporary name is a sync, so a change that only retires a record of no
//! bytes fails it. A change that carries the boot id in the record's name, as a run directory's name carries
//! its owner's, closes the fault across a boot and not in this test, which stays within one boot; such a change
//! gives the emptied record a name of another boot here.
//!
//! The test needs `strace` on the `PATH`; where it is missing the test fails and says so. Found by the outside
//! seat `outside-attack-faults` (h83) of the portable memory interface campaign; its commands and figures stand
//! in its finding `OUTSIDE-attack-empty-run-record-behind-a-power-cut`.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::os::unix::process::CommandExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use host_runtime::model_execution::subprocess::group_registry::{
    GroupRecord, StateRoot, new_group_nonce, sweep_orphaned_groups,
};
use rustix::process::{Pid, Signal, kill_process};

const DATA_DIR_ENV: &str = "EIDNARA_TEST_GROUP_RECORD_DATA_DIR";
const LEADER_ENV: &str = "EIDNARA_TEST_GROUP_RECORD_LEADER";
const CHILD_ROLE: &str = "a_host_publishes_a_group_record_and_ends";

/// The child role: a host that records the leader's group, as a run's registrar does, and ends with no cleanup.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_host_publishes_a_group_record_and_ends() {
    let data_dir = PathBuf::from(std::env::var_os(DATA_DIR_ENV).expect("the data directory"));
    let leader: i32 = (std::env::var(LEADER_ENV).ok())
        .and_then(|pid| pid.parse().ok())
        .expect("the leader's process id");
    let root = StateRoot::resolve(Some(&data_dir)).expect("the state root resolves");
    let nonce = new_group_nonce().expect("a group nonce");
    let record = GroupRecord::record(&root, leader, &nonce).expect("the record is published");
    drop(record);
    std::process::exit(0);
}

/// A process that leads a group of its own, as a run's child does.
fn leader() -> Child {
    Command::new("/bin/sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .expect("a leader of its own group")
}

/// The child role under `strace` with `options`: its status and the record of its writes and syncs.
fn traced(data_dir: &Path, leader: &Child, options: &[&str]) -> (ExitStatus, String) {
    let calls = data_dir.with_extension("strace");
    let status = Command::new("strace")
        .args(["-f", "-y", "-qq", "-e", "trace=write,fsync,fdatasync"])
        .args(["-e", "signal=none"])
        .args(options)
        .arg("-o")
        .arg(&calls)
        .arg(std::env::current_exe().expect("this binary"))
        // One thread, so `strace` writes no call in two lines.
        .args(["--ignored", "--exact", "--test-threads=1", CHILD_ROLE])
        .env(DATA_DIR_ENV, data_dir)
        .env(LEADER_ENV, leader.id().to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the test needs `strace` on the PATH");
    let record = std::fs::read_to_string(&calls).unwrap_or_default();
    assert!(
        record.contains("write("),
        "the child role under `strace`: {status:?}; `strace` needs leave to trace a child of its own"
    );
    (status, record)
}

/// A host publishes one record and ends; then, where `cut`, the record's bytes are taken unless a sync call of
/// that host named the record; then the sweep of a host that starts behind it.
fn the_sweep_behind_a_host_that_ended(cut: bool) {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let data_dir = scratch.path().join("data");
    std::fs::create_dir(&data_dir).expect("the data directory");
    let mut leader = leader();
    let (status, calls) = traced(&data_dir, &leader, &[]);
    assert!(status.success(), "the child role: {status:?}\n{calls}");
    // A cut ends every process, the recorded group among them.
    leader.kill().expect("the leader is ended");
    leader.wait().expect("the leader is reaped");

    let root = StateRoot::resolve(Some(&data_dir)).expect("the state root resolves");
    let record = std::fs::read_dir(root.path())
        .expect("the registry")
        .map(|entry| entry.expect("a registry entry").path())
        .find(|path| path.is_file())
        .expect("the published record");
    let name = (record.file_name().and_then(|name| name.to_str())).expect("the record's name");
    let (published, unpublished) = (format!("/{name}>"), format!("/.{name}.tmp>"));
    // Bytes written behind the rename stand in the record of calls under the published name.
    let before_the_rename: usize = (calls.lines())
        .filter(|call| call.contains("write(") && call.contains(&unpublished))
        .filter_map(|call| call.rsplit(" = ").next()?.parse::<usize>().ok())
        .sum();
    let whole = std::fs::metadata(&record).expect("the record").len();
    assert_eq!(before_the_rename as u64, whole, "the calls:\n{calls}");
    let is_sync = |call: &&str| call.contains("sync(") && call.ends_with(" = 0");
    let synced = (calls.lines().filter(is_sync))
        .any(|call| call.contains(&published) || call.contains(&unpublished));
    if cut && !synced {
        std::fs::write(&record, b"").expect("the record is left with no bytes");
    }

    let swept = sweep_orphaned_groups(&root);
    let bytes = if synced { "synced" } else { "never synced" };
    // The sweep's rule for a record of no bytes passes the assertions behind this one with no sync at all.
    let last_call = calls.lines().rfind(|call| call.contains(&unpublished));
    assert!(
        !cut || last_call.as_ref().is_some_and(is_sync),
        "the last call on the record under its temporary name is no sync: {last_call:?}; the sweep: {swept:?}"
    );
    assert!(
        swept.is_ok(),
        "the sweep: {swept:?}; the record's bytes were {bytes}"
    );
    assert!(
        !record.exists(),
        "the sweep left the record in the registry"
    );
}

/// The control: the host ends with no step of its own and every byte it wrote stands, as behind a kill.
#[test]
fn the_sweep_retires_the_record_of_a_host_that_was_killed() {
    the_sweep_behind_a_host_that_ended(false);
}

/// The cut: the bytes the host wrote and never synced are gone, and the record's published name stands.
#[test]
fn the_sweep_retires_a_record_whose_bytes_a_power_cut_took() {
    the_sweep_behind_a_host_that_ended(true);
}

/// A record that could not be synced is not published, and the registrar then withholds the run's exec.
#[test]
fn a_record_whose_sync_fails_is_not_published() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let data_dir = scratch.path().join("data");
    std::fs::create_dir(&data_dir).expect("the data directory");
    // The registry stands ahead of the host, whose first sync is then the record's.
    let root = StateRoot::resolve(Some(&data_dir)).expect("the state root resolves");
    let mut leader = leader();
    let fails = "inject=fsync:error=EIO:when=1";
    let (status, calls) = traced(&data_dir, &leader, &["-e", fails]);
    leader.kill().expect("the leader is ended");
    leader.wait().expect("the leader is reaped");

    let failed = calls.lines().find(|call| call.contains("EIO"));
    assert!(
        failed.is_some_and(|call| call.contains(".tmp>")),
        "the failed sync is not the record's:\n{calls}"
    );
    assert!(!status.success(), "the host published its record:\n{calls}");
    let left = (std::fs::read_dir(root.path()).expect("the registry"))
        .map(|entry| entry.expect("a registry entry").path())
        .find(|path| path.is_file());
    assert_eq!(left, None);
}

/// What a cut left of a record that an earlier build renamed with no sync: a published name with no bytes. It
/// names no group, and the sweep retires it; a sweep that retains it fails every later start of the daemon. The
/// process id in its name may be another group's by now, so the sweep sends that group no signal.
#[test]
fn the_sweep_retires_a_record_of_no_bytes_that_an_earlier_build_left() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let root = StateRoot::resolve(Some(scratch.path())).expect("the state root resolves");
    let mut other = leader();
    let record = root.path().join(format!("{}-00c0ffee00c0ffee", other.id()));
    std::fs::write(&record, b"").expect("a record of no bytes");

    let swept = sweep_orphaned_groups(&root);
    // The group ends by this signal alone where the sweep sent it none, and no sweep would send it.
    let pid = i32::try_from(other.id()).ok().and_then(Pid::from_raw);
    kill_process(pid.expect("a process id"), Signal::USR1).expect("the group's end");
    let ended = other.wait().expect("the group is reaped");
    let sent = Signal::USR1.as_raw();
    assert_eq!(ended.signal(), Some(sent), "the sweep signaled the group");
    assert!(matches!(swept, Ok(0)), "the sweep: {swept:?}");
    assert!(
        !record.exists(),
        "the sweep left the record in the registry"
    );
}

/// A record that holds bytes the sweep cannot read may fence a live group of this boot. A sweep that retires
/// every record it cannot verify, and not the one of no bytes alone, deletes that fence, and one that keeps such a
/// record and reports no failure lets the daemon start beside the group. One byte is bytes, and so are the NUL
/// bytes a cut can give back for a record's length, and bytes that are no text. A link is no record of this host,
/// whatever it names: a sweep that looks at the path ahead of its pinned read finds the empty file behind the link.
/// Each of them stands alone beside records of no bytes, so the sweep's failure is its own. The sweep walks the
/// registry in the directory's own order, so of two records of no bytes the one listed first is made the entry that
/// stays: a sweep that ends at the first record it keeps leaves the one listed behind it.
#[test]
fn the_sweep_keeps_a_damaged_record_beside_the_one_of_no_bytes_it_retires() {
    let damaged: [&[u8]; 4] = [b"v4\nno record\n", b"\n", &[0; 64], &[0xff; 8]];
    for bytes in damaged.into_iter().map(Some).chain([None]) {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let root = StateRoot::resolve(Some(scratch.path())).expect("the state root resolves");
        let listed = || {
            (std::fs::read_dir(root.path()).expect("the registry"))
                .map(|entry| entry.expect("a registry entry").path())
        };
        let mut empty: Vec<PathBuf> = [41999, 42000, 42001]
            .map(|pid| root.path().join(format!("{pid}-00c0ffee00c0ffee")))
            .into();
        for record in &empty[..2] {
            std::fs::write(record, b"").expect("a record of no bytes");
        }
        let kept = (listed().find(|path| empty.contains(path))).expect("the record listed first");
        empty.retain(|record| *record != kept);
        if let Some(bytes) = bytes {
            std::fs::write(&kept, bytes).expect("a damaged record");
        } else {
            let elsewhere = scratch.path().join("elsewhere");
            std::fs::write(&elsewhere, b"").expect("an empty file outside the registry");
            std::fs::remove_file(&kept).expect("the record makes way");
            std::os::unix::fs::symlink(&elsewhere, &kept).expect("a link to it");
        }
        // A link made anew may be listed behind the record that stood beside it, and is listed ahead of a later one.
        std::fs::write(&empty[1], b"").expect("a later record of no bytes");
        let mut behind = listed().skip_while(|path| *path != kept);
        assert!(
            behind.any(|path| empty.contains(&path)),
            "no record of no bytes is listed behind the entry that stays"
        );

        let swept = sweep_orphaned_groups(&root);
        assert!(swept.is_err(), "the sweep beside {bytes:?}: {swept:?}");
        match bytes {
            Some(bytes) => assert_eq!(std::fs::read(&kept).ok().as_deref(), Some(bytes)),
            None => assert!(kept.is_symlink(), "the sweep removed the link"),
        }
        let left: Vec<_> = empty.iter().filter(|record| record.exists()).collect();
        assert!(
            left.is_empty(),
            "the sweep left records of no bytes: {left:?}"
        );
    }
}
