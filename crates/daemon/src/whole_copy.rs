//! A whole copy of the two stores, written by the daemon that holds them open, and the check of such a copy
//! before a daemon serves from it.
//!
//! A file copy of a data root that a daemon has open takes each store's file, its log and the record of
//! acknowledged commits at different moments. This copy takes the Memory Store and then the Kernel by SQLite's
//! own backup, each as one file with no log beside it, then the artifact objects, and names every file with its
//! length and SHA-256 in one manifest that is written last. The Kernel is taken behind the Memory Store, so a
//! copy never holds a capture job as finished whose statement the Kernel's copy lacks.
//!
//! The copy is laid out as a data home holds its stores, `eidnara/context/` under the destination, so putting
//! that directory in a stopped daemon's place is the restore. An open that finds the manifest reads every file
//! it names and refuses the stores where one differs.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::backup::Backup;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::HandlerCore;
use crate::dispatch::{PreparedOutcome, PreparedOutput};
use crate::kernel_routes::blocking;
use host_runtime::RouteHandle;
use kernel::{BackupRequest, KernelStore};

pub(crate) const COPY: &str = "store.copy";
/// The manifest's name under `eidnara/context/`. It is written last, so a copy that was cut holds none.
pub(crate) const MANIFEST: &str = "whole-copy.json";
/// The name the manifest takes once an open has checked the copy: from then on the stores change.
const CHECKED: &str = "whole-copy.checked.json";
const COPY_BUDGET: Duration = Duration::from_secs(120);
const OBJECTS: &str = "kernel/artifacts/objects";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyRequest {
    /// An absolute path that names no file yet, in a directory of the daemon's user.
    destination: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    format: u32,
    written_at_ms: i64,
    /// The Kernel's newest commit in the copy.
    kernel_commit_seq: i64,
    /// Each file of the copy by its path under `eidnara/context/`.
    files: Vec<CopiedFile>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CopiedFile {
    path: String,
    bytes: u64,
    sha256: String,
}

fn digest(path: &Path) -> io::Result<(u64, String)> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 16];
    let mut bytes = 0_u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        bytes += read as u64;
    }
    Ok((bytes, format!("{:x}", hasher.finalize())))
}

fn private_dir(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}

/// The Memory Store's file as one database with no log beside it, read through a connection of its own, so the
/// store's own connection serves requests meanwhile.
fn copy_memory_store(source: &Path, target: &Path) -> Result<(), String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let from = Connection::open_with_flags(source, flags).map_err(|error| error.to_string())?;
    from.busy_timeout(Duration::from_secs(10))
        .map_err(|error| error.to_string())?;
    File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(target)
        .map_err(|error| error.to_string())?;
    let mut to = Connection::open(target).map_err(|error| error.to_string())?;
    // One step takes every page inside one read, so the copy is the store at one moment.
    Backup::new(&from, &mut to)
        .and_then(|backup| backup.step(-1))
        .map_err(|error| error.to_string())?;
    let mode: String = to
        .pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))
        .map_err(|error| error.to_string())?;
    if !mode.eq_ignore_ascii_case("delete") {
        return Err(format!(
            "the copy of the Memory Store kept journal mode {mode}"
        ));
    }
    Ok(())
}

/// Copies every regular file below `from` to the same place below `to`, and lists each under `prefix`.
fn copy_objects(
    from: &Path,
    to: &Path,
    prefix: &str,
    files: &mut Vec<CopiedFile>,
) -> io::Result<()> {
    private_dir(to)?;
    let mut entries = match fs::read_dir(from) {
        Ok(entries) => entries.collect::<io::Result<Vec<_>>>()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        let Some(text) = name.to_str() else { continue };
        let kind = entry.file_type()?;
        let listed = format!("{prefix}/{text}");
        if kind.is_dir() {
            copy_objects(&entry.path(), &to.join(&name), &listed, files)?;
        } else if kind.is_file() {
            let target = to.join(&name);
            let mut out = File::options()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&target)?;
            io::copy(&mut File::open(entry.path())?, &mut out)?;
            out.sync_all()?;
            let (bytes, sha256) = digest(&target)?;
            files.push(CopiedFile {
                path: listed,
                bytes,
                sha256,
            });
        }
    }
    Ok(())
}

fn listed(context: &Path, path: &str) -> io::Result<CopiedFile> {
    let (bytes, sha256) = digest(&context.join(path))?;
    Ok(CopiedFile {
        path: path.to_owned(),
        bytes,
        sha256,
    })
}

/// Writes the copy of the stores that `kernel` stands among into `destination` and returns its manifest.
fn write(kernel: &KernelStore, destination: &Path) -> Result<Manifest, String> {
    let text = |error: io::Error| error.to_string();
    if !destination.is_absolute() || destination.symlink_metadata().is_ok() {
        return Err("the destination is an absolute path that names nothing yet".to_owned());
    }
    let live = kernel
        .database_path()
        .parent()
        .and_then(Path::parent)
        .ok_or("the Kernel's store names no context directory")?
        .to_owned();
    // The copy is made under another name and takes its own when the manifest stands, so a copy that was cut
    // leaves nothing under the name that was asked for.
    let unfinished = PathBuf::from(format!("{}.unfinished", destination.display()));
    if unfinished.symlink_metadata().is_ok() {
        return Err(format!(
            "{} stands from a copy that was cut; remove it",
            unfinished.display()
        ));
    }
    let context = unfinished.join("eidnara").join("context");
    private_dir(&context.join("kernel")).map_err(text)?;
    // The Memory Store first and the Kernel behind it: see the module's first lines.
    copy_memory_store(&live.join("store.db"), &context.join("store.db"))?;
    let backup = kernel
        .backup(BackupRequest {
            destination_directory: context.join("kernel"),
            deadline: Instant::now() + COPY_BUDGET,
            capture_pin_expires_at: None,
        })
        .map_err(|error| format!("the Kernel's backup: {error}"))?;
    fs::rename(
        &backup.destination_path,
        context.join("kernel/kernel.sqlite"),
    )
    .map_err(text)?;
    let mut files = vec![
        listed(&context, "store.db").map_err(text)?,
        listed(&context, "kernel/kernel.sqlite").map_err(text)?,
    ];
    copy_objects(
        &live.join(OBJECTS),
        &context.join(OBJECTS),
        OBJECTS,
        &mut files,
    )
    .map_err(text)?;
    let manifest = Manifest {
        format: 1,
        written_at_ms: crate::now_ms(),
        kernel_commit_seq: backup.captured_commit_seq,
        files,
    };
    let unpublished = context.join(format!(".{MANIFEST}.tmp"));
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&unpublished)
        .map_err(text)?;
    file.write_all(&serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?)
        .and_then(|()| file.sync_all())
        .map_err(text)?;
    fs::rename(&unpublished, context.join(MANIFEST)).map_err(text)?;
    File::open(&context)
        .and_then(|directory| directory.sync_all())
        .map_err(text)?;
    fs::rename(&unfinished, destination).map_err(text)?;
    if let Some(parent) = destination.parent() {
        File::open(parent)
            .and_then(|directory| directory.sync_all())
            .map_err(text)?;
    }
    Ok(manifest)
}

/// Checks the copy in `context` where a manifest stands there: every file it names has its length and digest, and
/// no log stands beside a store. A context with no manifest passes, as one whose copy an earlier open checked.
pub(crate) fn check(context: &Path) -> Result<(), String> {
    let manifest = match fs::read(context.join(MANIFEST)) {
        Ok(bytes) => serde_json::from_slice::<Manifest>(&bytes)
            .map_err(|error| format!("{MANIFEST} cannot be read: {error}"))?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{MANIFEST} cannot be read: {error}")),
    };
    if manifest.format != 1 {
        return Err(format!(
            "{MANIFEST} is of format {}, which this build does not know",
            manifest.format
        ));
    }
    for name in [
        "store.db-wal",
        "store.db-journal",
        "kernel/kernel.sqlite-wal",
        "kernel/kernel.sqlite-journal",
    ] {
        if context.join(name).symlink_metadata().is_ok() {
            return Err(format!(
                "{name} stands beside a store of the copy, which was written with none"
            ));
        }
    }
    for file in &manifest.files {
        match digest(&context.join(&file.path)) {
            Ok((bytes, sha256)) if bytes == file.bytes && sha256 == file.sha256 => {}
            Ok(_) => return Err(format!("{} differs from what {MANIFEST} names", file.path)),
            Err(error) => return Err(format!("{}: {error}", file.path)),
        }
    }
    fs::rename(context.join(MANIFEST), context.join(CHECKED)).map_err(|error| error.to_string())
}

impl HandlerCore {
    /// Writes a whole copy of the stores into the request's `destination` and answers its position and size.
    pub(crate) async fn handle_store_copy(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, body) = match self.kernel_request::<CopyRequest>(channel, request, COPY) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let started = Instant::now();
        let written = blocking(move || write(&scope.store, &body.destination)).await;
        let answer = match written {
            Ok(Ok(manifest)) => json!({
                "kind": "copied",
                "kernel_commit_seq": manifest.kernel_commit_seq,
                "files": manifest.files.len(),
                "bytes": manifest.files.iter().map(|file| file.bytes).sum::<u64>(),
                "elapsed_ms": u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            }),
            Ok(Err(reason)) => {
                json!({ "kind": "terminal", "terminal": "refused", "reason": reason })
            }
            Err(_) => json!({ "kind": "terminal", "terminal": "unavailable" }),
        };
        PreparedOutcome::Response(PreparedOutput::json(answer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A data home with a Kernel store and, in the Memory Store's place, a database in WAL mode with one row: the
    /// copy takes pages, whatever the schema.
    fn home() -> (tempfile::TempDir, KernelStore, PathBuf) {
        let home = tempfile::tempdir().unwrap();
        let context = home.path().join("eidnara/context");
        private_dir(&context).unwrap();
        let memory = Connection::open(context.join("store.db")).unwrap();
        memory
            .execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE said(text); INSERT INTO said VALUES ('kept');")
            .unwrap();
        let kernel = KernelStore::open(context.join("kernel")).unwrap();
        let destination = home.path().join("copy");
        (home, kernel, destination)
    }

    #[test]
    fn a_copy_passes_its_check_once_and_opens_as_the_stores_it_was_taken_from() {
        let (_home, kernel, destination) = home();
        write(&kernel, &destination).unwrap();
        let copied = destination.join("eidnara/context");
        assert!(!copied.join("store.db-wal").exists());
        assert_eq!(check(&copied), Ok(()));
        assert!(copied.join(CHECKED).exists() && !copied.join(MANIFEST).exists());
        let said: String = Connection::open(copied.join("store.db"))
            .unwrap()
            .query_row("SELECT text FROM said", [], |row| row.get(0))
            .unwrap();
        assert_eq!(said, "kept");
        KernelStore::open(copied.join("kernel")).unwrap();
        // A second open finds no manifest and checks nothing: the stores have changed since.
        assert_eq!(check(&copied), Ok(()));
    }

    #[test]
    fn a_copy_that_changed_is_refused_by_the_file_that_differs_and_keeps_its_manifest() {
        let (_home, kernel, destination) = home();
        write(&kernel, &destination).unwrap();
        let copied = destination.join("eidnara/context");
        let mut bytes = fs::read(copied.join("store.db")).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(copied.join("store.db"), bytes).unwrap();
        let refusal = check(&copied).unwrap_err();
        assert!(refusal.starts_with("store.db differs"), "{refusal}");
        assert!(copied.join(MANIFEST).exists());
    }

    #[test]
    fn a_log_beside_a_copied_store_is_refused() {
        let (_home, kernel, destination) = home();
        write(&kernel, &destination).unwrap();
        let copied = destination.join("eidnara/context");
        fs::write(
            copied.join("kernel/kernel.sqlite-wal"),
            b"frames of another store",
        )
        .unwrap();
        let refusal = check(&copied).unwrap_err();
        assert!(
            refusal.starts_with("kernel/kernel.sqlite-wal stands beside"),
            "{refusal}"
        );
    }

    #[test]
    fn a_destination_that_stands_is_refused_and_left_as_it_is() {
        let (_home, kernel, destination) = home();
        fs::create_dir(&destination).unwrap();
        assert!(write(&kernel, &destination).is_err());
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
    }
}
