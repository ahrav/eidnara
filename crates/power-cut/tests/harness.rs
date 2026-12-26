//! The harness on stores whose faults are known: each loss it is to find is found, and each record or check it cannot
//! judge by fails.
//!
//! The tests need `strace` on the `PATH`, with leave to trace a child of its own.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use power_cut::{acknowledge, acknowledged, answer, answered, check_the_states, root};

/// A thinning that keeps no operation of these short runs but the first and the last.
const NONE_BETWEEN: usize = 1_000_000;

/// What `check_the_states` says where it fails, and `None` where it passes.
fn failure(run_role: &str, check_role: &str, every: usize) -> Option<String> {
    let checked = catch_unwind(AssertUnwindSafe(|| {
        check_the_states(run_role, check_role, every)
    }));
    checked
        .err()
        .map(|said| *said.downcast::<String>().expect("a message"))
}

fn write_file(name: &str, synced: bool) {
    let mut file = std::fs::File::create(root().join(name)).expect("a file");
    file.write_all(name.as_bytes()).expect("its bytes");
    if synced {
        file.sync_all().expect("its sync");
    }
}

fn sync_root_and_its_holder() {
    for directory in [root(), root().join("..")] {
        let directory = std::fs::File::open(directory).expect("a directory");
        directory.sync_all().expect("its sync");
    }
}

/// Answers for a file ahead of its sync, and never syncs a directory.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_answers_ahead_of_its_syncs() {
    std::fs::create_dir(root()).expect("the root");
    write_file("first", false);
    acknowledge("file first written");
    write_file("second", true);
    acknowledge("file second written");
}

/// Answers for a file ahead of its sync, and loses nothing behind any other operation.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_is_late_by_one_sync() {
    std::fs::create_dir(root()).expect("the root");
    write_file("first", false);
    sync_root_and_its_holder();
    acknowledge("file first written");
    let file = std::fs::File::open(root().join("first")).expect("the file");
    file.sync_all().expect("its sync");
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_writes_through_two_descriptors() {
    std::fs::create_dir(root()).expect("the root");
    let mut file = std::fs::File::create(root().join("shared")).expect("a file");
    let mut copy = file.try_clone().expect("a second descriptor");
    file.write_all(b"sha").expect("its first bytes");
    copy.write_all(b"red").expect("its last bytes");
    file.sync_all().expect("its sync");
    sync_root_and_its_holder();
    acknowledge("file shared written");
}

/// Writes one answer in two parts.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_whose_answer_is_recorded_in_parts() {
    std::fs::create_dir(root()).expect("the root");
    let acks = std::env::var_os("EIDNARA_TEST_POWER_CUT_ACKS").expect("the file of answers");
    let mut acks = std::fs::File::create(acks).expect("the file of answers");
    for part in ["file lo", "st written\n"] {
        acks.write_all(part.as_bytes()).expect("a part");
    }
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_check_of_each_answered_file() {
    let acknowledged = acknowledged();
    let lost = |name: &str| std::fs::read(root().join(name)).ok() != Some(name.into());
    let faults = answered(&acknowledged, "file").filter(|(name, _)| lost(name));
    answer(
        faults
            .map(|(name, _)| format!("LOST file {name}"))
            .collect(),
    );
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_check_that_ends_badly_behind_its_answer() {
    answer(Vec::new());
    panic!("behind the answer");
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_moves_a_file_beside_its_directory() {
    std::fs::create_dir_all(root().join("a")).expect("the root");
    acknowledge("opened");
    write_file("a/b", true);
    std::fs::rename(root().join("a/b"), root().join("b")).expect("a move");
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_check_that_the_file_was_moved() {
    let held = root().join("a/b").exists();
    answer(if held {
        vec!["HELD".into()]
    } else {
        Vec::new()
    });
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_run_whose_scratch_name_is_taken() {
    let theirs = std::env::temp_dir().join(format!("power-cut-{}-store0", std::process::id()));
    std::fs::create_dir(&theirs).expect("another's directory");
    std::fs::write(theirs.join("kept"), b"").expect("another's file");
    let said = failure("a_store_that_writes_through_two_descriptors", CHECK, 1);
    let kept = theirs.join("kept").exists();
    let _ = std::fs::remove_dir_all(&theirs);
    assert_eq!((said, kept), (None, true));
}

const CHECK: &str = "a_check_of_each_answered_file";

#[test]
fn a_store_that_answers_ahead_of_its_syncs_fails_in_each_kind_but_a_kill() {
    let said = failure("a_store_that_answers_ahead_of_its_syncs", CHECK, 1).expect("a failure");
    for kind in ["kill", "bytes", "names", "dir", "unsynced"] {
        let row = said
            .lines()
            .find(|line| line.split(' ').next() == Some(kind));
        let faulty = row
            .and_then(|row| row.split_whitespace().nth(3))
            .expect("a count");
        assert_eq!(faulty == "0", kind == "kill", "{kind}: {said}");
    }
}

#[test]
fn two_layouts_of_the_same_files_are_two_states() {
    let run_role = "a_store_that_moves_a_file_beside_its_directory";
    let said = failure(run_role, "a_check_that_the_file_was_moved", 1).expect("a failure");
    assert!(said.contains("behind states a cut may leave"), "{said}");
}

#[test]
fn a_thinned_run_keeps_the_states_behind_each_answer() {
    let said = failure("a_store_that_is_late_by_one_sync", CHECK, NONE_BETWEEN);
    assert!(said.expect("a failure").contains("LOST file"));
}

#[test]
fn a_write_through_a_copied_descriptor_lands_behind_the_first() {
    let said = failure("a_store_that_writes_through_two_descriptors", CHECK, 1);
    assert_eq!(said, None);
}

#[test]
fn a_record_whose_answers_are_not_the_ones_given_fails() {
    let said = failure("a_store_whose_answer_is_recorded_in_parts", CHECK, 1).expect("a failure");
    assert!(said.contains("the record lacks a line"), "{said}");
}

#[test]
fn a_check_that_ends_badly_behind_its_answer_is_a_fault() {
    let run_role = "a_store_that_writes_through_two_descriptors";
    let said = failure(run_role, "a_check_that_ends_badly_behind_its_answer", 1);
    assert!(said.expect("a failure").contains("DIED"));
}

#[test]
fn a_directory_that_stands_at_a_scratch_name_is_left_whole() {
    let run = std::process::Command::new(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", "a_run_whose_scratch_name_is_taken"])
        .output()
        .expect("a run");
    assert!(run.status.success(), "{run:?}");
}

#[test]
fn a_number_that_does_not_parse_fails_the_run() {
    let run = std::process::Command::new(std::env::current_exe().expect("this binary"))
        .args([
            "--exact",
            "a_write_through_a_copied_descriptor_lands_behind_the_first",
        ])
        .env("EIDNARA_TEST_POWER_CUT_EVERY", "all")
        .output()
        .expect("a run");
    assert!(String::from_utf8_lossy(&run.stdout).contains("names no number of operations"));
}
