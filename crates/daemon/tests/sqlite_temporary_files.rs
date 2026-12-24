#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use memory_store::{MemoryStore, NoteCasOutcome, NoteWriteInput};

const CHILD_ROOT: &str = "EIDNARA_SQLITE_TEMPORARY_FILES_ROOT";

fn temporary_directory(root: &Path) -> PathBuf {
    root.join("eidnara").join("sqlite-tmp")
}

/// The child has neither variable SQLite takes a directory from, so without a named one it writes to `/var/tmp`.
#[test]
fn a_store_that_spills_writes_its_temporary_file_under_the_data_root_alone() {
    for standing_mode in [None, Some(0o755), Some(0o600)] {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().canonicalize().unwrap();
        let directory = temporary_directory(&root);
        if let Some(mode) = standing_mode {
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::set_permissions(&directory, Permissions::from_mode(mode)).unwrap();
        }
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_serving_process_rewrites_a_long_row",
                "--nocapture",
                "--include-ignored",
            ])
            .env(CHILD_ROOT, &root)
            .env_remove("SQLITE_TMPDIR")
            .env_remove("TMPDIR")
            .current_dir("/")
            .output()
            .unwrap();
        let stderr = String::from_utf8(child.stderr).unwrap();
        assert!(child.status.success(), "{stderr}");
        let open: Vec<&Path> = stderr
            .lines()
            .filter_map(|line| line.strip_prefix("open in the transaction: "))
            .map(Path::new)
            .collect();
        assert!(!open.is_empty(), "the store did not spill: {stderr}");
        for file in open {
            assert_eq!(file.parent(), Some(directory.as_path()));
        }
        let mode = std::fs::metadata(&directory).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o700, "standing mode {standing_mode:?}");
    }
}

#[test]
#[ignore = "the child process of the test above"]
fn a_serving_process_rewrites_a_long_row() {
    let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    daemon::name_sqlite_temporary_directory(&root).unwrap();
    let descriptor = daemon::managed_store_descriptor(&root).unwrap();
    let store = MemoryStore::open(&descriptor).unwrap();
    let note = store
        .insert_project_note(NoteWriteInput {
            project_path: "project",
            route_project_root: None,
            session_id: Some("session"),
            content: &"a".repeat(100_000),
            surface_condition: None,
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 1,
        })
        .unwrap();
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
                // SQLite overwrites a row of the same length in place, and journals each page it overwrites.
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
                for file in open_temporary_files() {
                    eprintln!("open in the transaction: {}", file.display());
                }
                Ok(Vec::new())
            },
        )
        .unwrap();
    let entries = || {
        std::fs::read_dir(temporary_directory(&root))
            .unwrap()
            .count()
    };
    assert_eq!(entries(), 0, "an entry stands behind the commit");
    drop(store);
    storage::delete_sqlite_family(&descriptor).unwrap();
    storage::verify_sqlite_family_removed(&descriptor).unwrap();
    assert_eq!(entries(), 0, "an entry stands behind the store's removal");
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
fn a_directory_that_sqlite_cannot_write_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let directory = temporary_directory(root.path());
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::set_permissions(&directory, Permissions::from_mode(0o500)).unwrap();
    assert_eq!(
        daemon::name_sqlite_temporary_directory(root.path()),
        Err("SQLite refused its temporary directory")
    );
}

#[test]
fn a_link_in_the_place_of_the_directory_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("eidnara")).unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), temporary_directory(root.path())).unwrap();
    assert_eq!(
        daemon::name_sqlite_temporary_directory(root.path()),
        Err("SQLite temporary directory could not be closed to other users")
    );
}
