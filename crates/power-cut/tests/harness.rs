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

/// A store that keeps what it answers for behind its syncs, without the ones that `left_out` names. The names stand
/// beside the calls; a sync named `""` is in every store. The root is synced behind its second directory, so the sync
/// named `creation` holds the names of files alone. `scrap` is never synced and never answered for: beside any other
/// unsynced file or directory it gives the kind `unsynced` a state, and as the last file made ahead of the first answer
/// it is all that a state loses there which loses the last name alone. The answer for `fourth` comes behind the one for
/// `sub/third`, and a sync of the root behind both, so that a lost `sub/third` stands beside a later answer that holds,
/// in a state that its own directory alone leaves.
fn a_store_without_the_sync(left_out: &str) {
    let at = |name: &str| root().join(name);
    let sync = |of: &str, name: &str| {
        if of != left_out {
            let synced = std::fs::File::open(at(name)).expect("a file or a directory");
            synced.sync_all().expect("its sync");
        }
    };
    std::fs::create_dir(root()).expect("the root");
    sync("holder", "..");
    std::fs::create_dir(at("sub")).expect("a second directory");
    sync("", ".");
    write_file("first", true);
    write_file("old", true);
    write_file("out", true);
    for (name, bytes) in [
        ("new", "second"),
        ("spare", "sub/third"),
        ("fourth", "fourth and more"),
    ] {
        std::fs::write(at(name), bytes).expect("a file");
        let written = std::fs::File::open(at(name)).expect("the file");
        written.sync_data().expect("a sync of its data alone");
    }
    write_file("scrap", false);
    sync("creation", ".");
    acknowledge("file first written");
    let fourth = std::fs::File::options().write(true).open(at("fourth"));
    let fourth = fourth.expect("the file");
    fourth.set_len(6).expect("a cut");
    fourth.set_len(6).expect("a second cut");
    sync("cuts", "fourth");
    std::fs::hard_link(at("spare"), at("sub/third")).expect("a second name");
    sync("second name", "sub");
    acknowledge("file sub/third written");
    acknowledge("file fourth written");
    sync("", ".");
    std::fs::rename(at("out"), at("sub/in")).expect("a move into the second directory");
    sync("move in", "sub");
    sync("move out", ".");
    acknowledge("gone out now");
    std::fs::rename(at("new"), at("second")).expect("a move");
    sync("rename", ".");
    acknowledge("file second written");
    std::fs::remove_file(at("old")).expect("a removal");
    sync("removal", ".");
    acknowledge("gone old now");
    std::fs::write(at("fifth"), "fifth").expect("a file");
    sync("last file", "fifth");
    sync("last file", ".");
    acknowledge("file fifth written");
}

/// One child role for each store of [`a_store_without_the_sync`], and a test that holds the kinds which count a faulty
/// state behind it: none for the store with each of its syncs. The kinds are worked from the module documentation of
/// `power_cut` and from two rules of its `cuts`: a state of `dir` that equals the state of `names` is not counted, and
/// `unsynced` has a state where more than one file or directory is unsynced. `dir` loses the root's name, the names of
/// the files, or the move, where the directory it leaves or the one it enters had no sync; `names` holds them, since
/// another sync came behind each before the answer. `bytes` loses both cuts of one file's length, and the last file's
/// bytes. `names` loses the second name, the rename, the removal and the last file's name, with no sync behind them at
/// their answers. The second name and the removal stay unsynced, and behind the next sync of anything else `dir` loses
/// each in a state of its own. `unsynced` loses each.
macro_rules! stores_without_a_sync {
    ($($role:ident $left_out:literal $kinds:literal)*) => {
        $(
            #[test]
            #[ignore = "child role; the parent test launches it"]
            fn $role() {
                a_store_without_the_sync($left_out);
            }
        )*
        mod counts_a_faulty_state_in_its_kinds_alone {
            $(
                #[test]
                fn $role() {
                    let said = super::failure(stringify!($role), super::CHECK, 1);
                    let faulty = said.as_deref().map(super::faulty_kinds).unwrap_or_default();
                    assert_eq!(faulty.join(" "), $kinds, "{said:?}");
                }
            )*
        }
    };
}

stores_without_a_sync! {
    a_store_with_each_of_its_syncs "none" ""
    a_store_without_the_sync_of_its_holder "holder" "dir unsynced"
    a_store_without_the_sync_behind_a_creation "creation" "dir unsynced"
    a_store_without_the_sync_behind_two_cuts "cuts" "bytes unsynced"
    a_store_without_the_sync_behind_a_second_name "second name" "names dir unsynced"
    a_store_without_the_sync_behind_a_move_in "move in" "dir unsynced"
    a_store_without_the_sync_behind_a_move_out "move out" "dir unsynced"
    a_store_without_the_sync_behind_a_rename "rename" "names unsynced"
    a_store_without_the_sync_behind_a_removal "removal" "names dir unsynced"
    a_store_without_the_syncs_of_its_last_file "last file" "bytes names unsynced"
}

/// Removes an answered file and writes it again, with each sync and no second answer.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_writes_an_answered_file_again() {
    std::fs::create_dir(root()).expect("the root");
    write_file("first", true);
    sync_root_and_its_holder();
    acknowledge("file first written");
    std::fs::remove_file(root().join("first")).expect("a removal");
    write_file("first", true);
    sync_root_and_its_holder();
}

/// Makes a name by a call that the trace keeps and the record does not model.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_store_that_makes_a_link_by_name() {
    std::fs::create_dir(root()).expect("the root");
    std::os::unix::fs::symlink("first", root().join("second")).expect("a link");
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
    let kept = answered(&acknowledged, "gone").filter(|(name, _)| root().join(name).exists());
    answer(
        faults
            .map(|(name, _)| format!("LOST file {name}"))
            .chain(kept.map(|(name, _)| format!("KEPT file {name}")))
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

/// The kinds in whose row the table of `said` counts a faulty state.
fn faulty_kinds(said: &str) -> Vec<&str> {
    let faulty = |kind: &&str| {
        let row = said
            .lines()
            .find(|line| line.split(' ').next() == Some(*kind));
        let faulty = row.and_then(|row| row.split_whitespace().nth(3));
        faulty.expect("a count") != "0"
    };
    let kinds = ["kill", "bytes", "names", "dir", "unsynced"];
    kinds.into_iter().filter(faulty).collect()
}

#[test]
fn a_store_that_answers_ahead_of_its_syncs_fails_in_each_kind_but_a_kill() {
    let said = failure("a_store_that_answers_ahead_of_its_syncs", CHECK, 1).expect("a failure");
    let kinds = ["bytes", "names", "dir", "unsynced"];
    assert_eq!(faulty_kinds(&said), kinds, "{said}");
}

/// The states behind the operations that follow the one answer are checked. The state that loses nothing holds no file
/// behind the removal and an empty one behind the creation, and `bytes` loses the new file's bytes before their sync;
/// the old file stands in each state that loses the removal.
#[test]
fn a_store_that_breaks_an_answered_file_fails_behind_operations_that_are_no_answer() {
    let role = "a_store_that_writes_an_answered_file_again";
    let said = failure(role, CHECK, 1).expect("a failure");
    assert_eq!(faulty_kinds(&said), ["kill", "bytes"], "{said}");
}

#[test]
fn a_record_that_lacks_a_call_of_the_trace_fails() {
    let said = failure("a_store_that_makes_a_link_by_name", CHECK, 1).expect("a failure");
    assert!(said.contains("the record lacks these calls"), "{said}");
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
