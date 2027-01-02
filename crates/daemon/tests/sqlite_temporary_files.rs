#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use memory_store::{MemoryStore, NoteCasOutcome, NoteWriteInput};

const CHILD_ROOT: &str = "EIDNARA_SQLITE_TEMPORARY_FILES_ROOT";

const LEFT_BY_A_KILL: &str = "etilqs_left_by_a_kill";

fn temporary_directory(root: &Path) -> PathBuf {
    root.join("eidnara").join("sqlite-tmp")
}

fn names(directory: &Path) -> Vec<OsString> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect()
}

fn refusal(what: &str, path: &Path) -> String {
    format!(
        "SQLite temporary directory could not be secured: refusing insecure {what} at {}: \
         wrong type, owner, mode, or link count",
        path.display()
    )
}

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

/// So does one whose pages are written anew, and where that place is gone it writes none. The child has neither variable SQLite takes a directory from, so without a named one it writes to `/var/tmp`. In
/// the last case it has both, and without a named directory it writes to the one they name.
#[test]
fn a_store_that_spills_writes_its_temporary_file_under_the_data_root_alone() {
    for (standing_mode, with_variables) in [
        (None, false),
        (Some(0o755), false),
        (Some(0o600), false),
        (None, true),
    ] {
        let case = format!("standing mode {standing_mode:?}, variables {with_variables}");
        // The quotes in the root's name reach the statement that names the directory.
        let scratch = tempfile::Builder::new()
            .prefix("a \"user's\" ")
            .tempdir()
            .unwrap();
        let named_by_the_variables = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        let directory = temporary_directory(&root);
        if let Some(mode) = standing_mode {
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join(LEFT_BY_A_KILL), b"").unwrap();
            std::fs::set_permissions(&directory, Permissions::from_mode(mode)).unwrap();
        }
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "a_serving_process_rewrites_a_long_row",
                "--include-ignored",
            ])
            .env(CHILD_ROOT, &root)
            .env_remove("SQLITE_TMPDIR")
            .env_remove("TMPDIR")
            .current_dir("/");
        if with_variables {
            child
                .env("SQLITE_TMPDIR", named_by_the_variables.path())
                .env("TMPDIR", named_by_the_variables.path());
        }
        let child = child.output().unwrap();
        assert!(
            child.status.success(),
            "{case}: {}",
            String::from_utf8_lossy(&child.stdout)
        );
        assert_eq!(mode(&directory), 0o700, "{case}");
        // The start empties nothing, and the transaction and the store's removal leave nothing.
        let left: &[&str] = if standing_mode.is_some() {
            &[LEFT_BY_A_KILL]
        } else {
            &[]
        };
        assert_eq!(names(&directory), left, "{case}");
    }
}

#[test]
#[ignore = "the child process of the test above"]
fn a_serving_process_rewrites_a_long_row() {
    let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let descriptor = daemon::managed_store_descriptor(&root).unwrap();
    // This process removes the store at its end, so it takes no root that holds one.
    assert!(!root.join("eidnara").join("context").exists());
    // A mask that takes every bit at the creation leaves the directory as usable as any other.
    let mask = rustix::process::umask(rustix::fs::Mode::all());
    let named = daemon::name_sqlite_temporary_directory(&root);
    rustix::process::umask(mask);
    named.unwrap();
    let directory = temporary_directory(&root);
    let standing = names(&directory);
    let store = MemoryStore::open(&descriptor).unwrap();
    let insert = |content: &str| {
        store.insert_project_note(NoteWriteInput {
            project_path: "project",
            route_project_root: None,
            session_id: Some("session"),
            content,
            surface_condition: None,
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 1,
        })
    };
    let note = insert(&"a".repeat(100_000)).unwrap();
    store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "session",
            "tool",
            "update",
            None,
            |transaction| {
                // The statement journal keeps the replaced row's pages, more than the 64 KiB SQLite holds in memory.
                let outcome = transaction.update_note_cas(
                    "project",
                    note.id,
                    &note.status,
                    note.status_version,
                    Some(&"b".repeat(100_000)),
                    None,
                    None,
                    2,
                )?;
                assert!(matches!(outcome, NoteCasOutcome::Applied(_)));
                let open = open_temporary_files();
                assert!(!open.is_empty(), "the store did not spill");
                for file in open {
                    assert_eq!(file.parent(), Some(directory.as_path()));
                }
                Ok(Vec::new())
            },
        )
        .unwrap();
    assert_eq!(names(&directory), standing, "behind the commit");
    // A copy that the page cache holds is written to no file.
    for _ in 0..=memory_store::PAGE_CACHE_BUDGET_BYTES / 100_000 {
        insert(&"c".repeat(100_000)).unwrap();
    }
    let soon = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let copies = std::thread::scope(|scope| {
        let written = scope.spawn(|| store.rewrite_pages(u64::MAX, soon).unwrap());
        let mut copies = Vec::new();
        while !written.is_finished() {
            copies.extend(open_temporary_files());
        }
        assert!(written.join().unwrap());
        copies
    });
    assert!(!copies.is_empty(), "the copy of the store was not seen");
    for copy in &copies {
        assert_eq!(copy.parent(), Some(directory.as_path()));
    }
    let has_no_name = |copy: &PathBuf| copy.to_string_lossy().ends_with(" (deleted)");
    assert!(
        copies.iter().any(has_no_name),
        "a kill would leave {copies:?}"
    );
    assert_eq!(names(&directory), standing, "behind the rewrite");
    // SQLite would take another place for the copy.
    let aside = directory.with_extension("aside");
    std::fs::rename(&directory, &aside).unwrap();
    assert!(store.rewrite_pages(u64::MAX, soon).is_err());
    std::fs::rename(&aside, &directory).unwrap();
    drop(store);
    storage::delete_sqlite_family(&descriptor).unwrap();
    storage::verify_sqlite_family_removed(&descriptor).unwrap();
    assert_eq!(names(&directory), standing, "behind the store's removal");
}

fn open_temporary_files() -> Vec<PathBuf> {
    std::fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|entry| std::fs::read_link(entry.unwrap().path()).ok())
        .filter(|target| {
            let name = target.file_name();
            name.is_some_and(|name| name.as_encoded_bytes().starts_with(b"etilqs_"))
        })
        .collect()
}

#[test]
fn a_link_on_the_way_to_the_directory_is_refused() {
    for linked in ["eidnara", "eidnara/sqlite-tmp"] {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let within = elsewhere.path().join("sqlite-tmp");
        std::fs::create_dir(&within).unwrap();
        for directory in [elsewhere.path(), &within] {
            std::fs::set_permissions(directory, Permissions::from_mode(0o755)).unwrap();
        }
        let link = root.join(linked);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), &link).unwrap();
        assert_eq!(
            daemon::name_sqlite_temporary_directory(&root),
            Err(refusal("runtime directory component", &link)),
            "{linked}"
        );
        assert_eq!(mode(elsewhere.path()), 0o755, "{linked}");
        assert_eq!(mode(&within), 0o755, "{linked}");
        assert_eq!(names(elsewhere.path()), ["sqlite-tmp"], "{linked}");
    }
}

/// Others could have put a file into such a directory, and closing it now would not take that back.
#[test]
fn a_standing_directory_that_its_group_or_others_can_write_is_refused() {
    let own = "runtime directory was writable by other principals";
    for (open, standing_mode, what) in [
        ("above", 0o702, "runtime directory ancestor"),
        ("above/root/eidnara/sqlite-tmp", 0o720, own),
        ("above/root/eidnara/sqlite-tmp", 0o702, own),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        // As the roots of the first test: behind a link above the root, the message would name another path.
        let scratch = scratch.path().canonicalize().unwrap();
        let root = scratch.join("above/root");
        let directory = scratch.join(open);
        std::fs::create_dir_all(temporary_directory(&root)).unwrap();
        std::fs::set_permissions(&directory, Permissions::from_mode(standing_mode)).unwrap();
        assert_eq!(
            daemon::name_sqlite_temporary_directory(&root),
            Err(refusal(what, &directory)),
            "{open} {standing_mode:o}"
        );
        assert_eq!(mode(&directory), standing_mode, "{open} {standing_mode:o}");
    }
}
