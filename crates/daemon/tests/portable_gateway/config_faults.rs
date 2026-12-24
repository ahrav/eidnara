//! A Bind made in the instant of a fault in the daemon's read of a configuration file. The daemon reads
//! `memory.enabled` once, when the binding is made, and the binding keeps what that one read gave until it ends
//! (`memory_off.rs`). Each test here holds a tier whose file sets `memory.enabled` to `false` in every whole version
//! it ever has, makes a binding while a save of that file is under way or the file refuses its reader, lets the
//! fault end, and asks the binding. The contract's sentence gives the expected answers: where the configuration sets
//! `memory.enabled` to `false` when the binding is made, the binding reaches none of the project's memory. A binding
//! made behind the fault stands beside it, as the control that the file reads as `false` again.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::memory_off::{
    KEPT, answers, assert_none, assert_served, checkout, end, project_tier, served, switch_memory,
    user_tier,
};
use super::{Daemon, handle_of, mapped, start};

/// The document every whole version of the tier's file holds.
const OFF: &str = r#"{"memory":{"enabled":false}}"#;

/// What a reader meets at the tier's path where no whole document can be read.
#[derive(Clone, Copy)]
enum Fault {
    /// A save has moved the old file aside and has not written the new one. An editor that keeps a backup by
    /// renaming saves so, and a checkout that removes a file ahead of writing it.
    Aside,
    /// A save has truncated the file and has not written, as one that writes in place.
    Empty,
    /// A save has written the first half of the document.
    Half,
    /// The file holds the whole document under a mode that refuses its reader.
    Refused,
}

impl Fault {
    fn begin(self, file: &Path) {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        match self {
            Self::Aside => std::fs::rename(file, file.with_extension("jsonc~")).unwrap(),
            Self::Empty => std::fs::write(file, "").unwrap(),
            Self::Half => std::fs::write(file, &OFF[..OFF.len() / 2]).unwrap(),
            Self::Refused => {
                std::fs::write(file, OFF).unwrap();
                std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o000)).unwrap();
            }
        }
    }

    /// The fault's end: the whole document stands at the path for its reader.
    fn end(self, file: &Path) {
        match self {
            Self::Aside => {
                std::fs::write(file, OFF).unwrap();
                std::fs::remove_file(file.with_extension("jsonc~")).unwrap();
            }
            Self::Empty | Self::Half => std::fs::write(file, OFF).unwrap(),
            Self::Refused => {
                std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
            }
        }
    }
}

/// What the daemon read of the tier before the fault.
#[derive(Clone, Copy)]
enum Before {
    /// No whole document.
    Nothing,
    /// The whole document, which a route of the project was opened under.
    Whole,
    /// The whole document, and behind it the documents of this many other projects.
    WholeAndOthers(usize),
}

/// Makes a binding inside `fault` at the file of `tier` and checks that it serves nothing of the project's memory:
/// it answers the bytes of a binding made behind the fault, which are those of a project that holds no memory. The
/// first Bind is the control that the memory is there to find.
async fn a_binding_made_inside(fault: Fault, tier: fn(&Daemon, &Path) -> PathBuf, before: Before) {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let request = mapped("b-1", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    let file = tier(&daemon, &project);
    if !matches!(before, Before::Nothing) {
        switch_memory(&daemon, &project, &file, false).await;
        assert_none(&served(&daemon, &request, KEPT).await);
    }
    if let Before::WholeAndOthers(others) = before {
        for other in 0..others {
            let other = checkout(&daemon, &format!("other-{other}"));
            switch_memory(&daemon, &other, &project_tier(&daemon, &other), false).await;
        }
    }

    fault.begin(&file);
    if matches!(fault, Fault::Refused) && std::fs::read(&file).is_ok() {
        // No mode refuses this user, as it refuses root none, so the daemon meets no fault here.
        return;
    }
    let mut inside = daemon.gateway().with_clock(start);
    let handle = handle_of(&inside.bind(&request).await);
    fault.end(&file);

    let behind = served(&daemon, &request, KEPT).await;
    let held = answers(&inside, &handle, KEPT).await;
    end(&daemon, inside).await;
    assert_none(&behind);
    assert_eq!(
        held, behind,
        "the binding made inside the fault answers as the one made behind it"
    );
}

#[tokio::test]
async fn a_binding_made_while_a_save_holds_the_users_file_aside_serves_nothing() {
    a_binding_made_inside(Fault::Aside, user_tier, Before::Whole).await;
}

#[tokio::test]
async fn a_binding_made_while_a_save_holds_the_projects_file_aside_serves_nothing() {
    a_binding_made_inside(Fault::Aside, project_tier, Before::Whole).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_emptied_file_serves_nothing() {
    a_binding_made_inside(Fault::Empty, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_half_written_file_serves_nothing() {
    a_binding_made_inside(Fault::Half, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_refused_file_serves_nothing() {
    a_binding_made_inside(Fault::Refused, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_projects_emptied_file_serves_nothing() {
    a_binding_made_inside(Fault::Empty, project_tier, Before::Nothing).await;
}

/// The daemon keeps the last whole document of a tier it read, and answers a file it cannot read or parse from
/// that document. These two hold that fallback at the gateway: a loader that takes such a file for no file fails
/// them.
#[tokio::test]
async fn a_binding_made_inside_a_rewrite_of_the_users_file_in_place_serves_nothing() {
    a_binding_made_inside(Fault::Empty, user_tier, Before::Whole).await;
}

#[tokio::test]
async fn a_binding_made_inside_a_rewrite_of_the_projects_file_in_place_serves_nothing() {
    a_binding_made_inside(Fault::Half, project_tier, Before::Whole).await;
}

/// The daemon keeps the documents of eight projects. Eight other projects whose own files it read stand between
/// the project's whole document and the rewrite.
#[tokio::test]
async fn a_binding_made_inside_a_rewrite_in_place_behind_eight_other_projects_serves_nothing() {
    a_binding_made_inside(Fault::Empty, project_tier, Before::WholeAndOthers(8)).await;
}
