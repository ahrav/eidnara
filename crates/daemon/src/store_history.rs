//! The name of the history of the kernel store, which a bound answer of version 2 of the portable contract gives a
//! host. A prototype of outside seat h246; nothing lands from it.
//!
//! A host that was away comes back to a binding and cannot tell from any answer whether the store behind it is the one
//! it left. Where the store was put back from a copy, as the README's way back to an older build does, every record
//! that was retired, erased or corrected since the copy is served again as it stood. The record of this module stands
//! beside the `context` directory, outside what that copy holds: it names the store's file by device and inode and
//! holds the store's highest commit at its last open. A store that is another file than the record names, or that
//! stands below the record's commit, gets a new name, and a host that kept the old one sees at its next Bind that
//! nothing it holds is confirmed.
//!
//! What it leaves open: a store that is written over in place with a copy that stands at or above the commit of the
//! daemon's last open keeps its file and its name, and a whole data root put back keeps its record with it.

use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};

/// The record's file in the daemon's state directory, and the publication's in its run directory.
const RECORD_NAME: &str = "store-history";

/// The name, the store file's device and inode, and the store's highest commit when it was last opened.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    name: String,
    file: (u64, u64),
    tip: i64,
}

impl Record {
    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let name = lines.next()?.to_owned();
        let (device, inode) = lines.next()?.split_once(':')?;
        let tip = lines.next()?.parse().ok()?;
        let is_name = name.len() == 32 && name.bytes().all(|byte| byte.is_ascii_hexdigit());
        let file = (device.parse().ok()?, inode.parse().ok()?);
        is_name.then_some(Self { name, file, tip })
    }

    fn text(&self) -> String {
        let (device, inode) = self.file;
        format!("{}\n{device}:{inode}\n{}\n", self.name, self.tip)
    }
}

/// The record behind `before` for a store whose file is `file` and whose highest commit is `tip`. The name stays where
/// the store is the file that the record names and stands at or above the record's commit. Where no record stands,
/// the file is another one, or the store stands below the record, the name is `fresh`'s: the store is new to this
/// data root or was put back.
fn follow(
    before: Option<&Record>,
    file: (u64, u64),
    tip: i64,
    fresh: impl FnOnce() -> String,
) -> Record {
    match before {
        Some(record) if record.file == file && record.tip <= tip => Record {
            tip,
            ..record.clone()
        },
        _ => Record {
            name: fresh(),
            file,
            tip,
        },
    }
}

/// Where the record and the publication stand for the kernel store at `kernel_root`, which is `context/kernel` in a
/// daemon's state directory; `None` for any other layout, as a test's store in a directory of its own has.
fn places(kernel_root: &Path) -> Option<(PathBuf, PathBuf)> {
    let context = kernel_root.parent()?;
    let state = context.parent()?;
    let run = state.join("run");
    let shaped =
        kernel_root.file_name()? == "kernel" && context.file_name()? == "context" && run.is_dir();
    shaped.then(|| (state.join(RECORD_NAME), run.join(RECORD_NAME)))
}

/// Withdraws the published name ahead of the store's open, so that no Bind reads the name of an earlier open.
pub(crate) fn withdraw(kernel_root: &Path) {
    if let Some((_, publication)) = places(kernel_root) {
        let _ = std::fs::remove_file(publication);
    }
}

/// Records and publishes the name for the store that opened under `kernel_root` with the highest commit `tip`. It
/// answers a line for the daemon's log where the name is another one than the record held.
pub(crate) fn publish(kernel_root: &Path, tip: i64) -> Option<String> {
    let (record_path, publication) = places(kernel_root)?;
    let store = std::fs::metadata(kernel_root.join("kernel.sqlite")).ok()?;
    let before = std::fs::read_to_string(&record_path).ok();
    let before = before.and_then(|text| Record::parse(&text));
    let record = follow(before.as_ref(), (store.dev(), store.ino()), tip, fresh_name);
    write_whole(&record_path, &record.text()).ok()?;
    write_whole(&publication, &format!("{}\n", record.name)).ok()?;
    let renamed = before.filter(|before| before.name != record.name)?;
    Some(format!(
        "daemon: the kernel store is another file than this data root last opened, or stands below its commit {}: \
         its history has a new name, and a portable host that kept the old one is told so at its next Bind",
        renamed.tip
    ))
}

fn fresh_name() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::getrandom(&mut bytes).expect("the system's random source");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Writes `text` as the whole of `path`, for its owner alone, through a file beside it.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let staged = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    let mut file = options
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&staged)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    std::fs::rename(&staged, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name stays for the file the record names at or above its commit. It changes where the store stands below
    /// the record, which an implementation that compared the file alone would pass, and where the file is another
    /// one, which an implementation that compared the commit alone would pass.
    #[test]
    fn a_store_below_its_record_or_of_another_file_gets_a_new_name() {
        let record = Record {
            name: "a".repeat(32),
            file: (7, 11),
            tip: 40,
        };
        let fresh = || "b".repeat(32);
        assert_eq!(follow(Some(&record), (7, 11), 40, fresh).name, record.name);
        let raised = follow(Some(&record), (7, 11), 52, fresh);
        assert_eq!(
            (raised.name.as_str(), raised.tip),
            (record.name.as_str(), 52)
        );
        let put_back = follow(Some(&record), (7, 11), 39, fresh);
        assert_eq!((put_back.name, put_back.tip), ("b".repeat(32), 39));
        assert_eq!(
            follow(Some(&record), (7, 12), 40, fresh).name,
            "b".repeat(32)
        );
        assert_eq!(follow(None, (7, 11), 0, fresh).name, "b".repeat(32));
    }

    /// A record reads back as it was written, and a text that is no record reads as none.
    #[test]
    fn a_record_reads_back_whole_and_a_cut_one_reads_as_none() {
        let record = Record {
            name: "0123456789abcdef".repeat(2),
            file: (64_769, 1_234_567),
            tip: 9,
        };
        assert_eq!(Record::parse(&record.text()), Some(record.clone()));
        let text = record.text();
        assert_eq!(Record::parse(&text[..text.len() - 3]), None);
        assert_eq!(Record::parse("not-a-name\n1:2\n3\n"), None);
    }

    /// A store put back under a state directory of the daemon's layout: the record outlives the copy, and the name
    /// that is published behind the copy is another one.
    #[test]
    fn a_store_put_back_from_a_copy_publishes_another_name() {
        let state = tempfile::tempdir().expect("a state directory");
        let kernel = state.path().join("context/kernel");
        std::fs::create_dir_all(&kernel).expect("the kernel directory");
        std::fs::create_dir(state.path().join("run")).expect("the run directory");
        std::fs::write(kernel.join("kernel.sqlite"), b"first").expect("a store file");
        let published = || std::fs::read_to_string(state.path().join("run").join(RECORD_NAME)).ok();
        assert_eq!(publish(&kernel, 12), None);
        let first = published().expect("a published name");
        // The same file at a later commit keeps its name, and a withdrawn name is published again.
        withdraw(&kernel);
        assert_eq!(published(), None);
        assert_eq!(publish(&kernel, 20), None);
        assert_eq!(published().as_deref(), Some(first.as_str()));
        // The copy is another file, as `cp -a` and a rename into place make one.
        std::fs::write(kernel.join("copy"), b"first").expect("the copy");
        std::fs::rename(kernel.join("copy"), kernel.join("kernel.sqlite"))
            .expect("the copy in place");
        assert!(publish(&kernel, 12).is_some_and(|line| line.contains("commit 20")));
        assert_ne!(published().expect("a published name"), first);
        // A store in a directory of its own, as a test's, has no record and publishes nothing.
        let alone = tempfile::tempdir().expect("a directory");
        assert_eq!(publish(alone.path(), 1), None);
        assert_eq!(
            std::fs::read_dir(alone.path())
                .expect("the directory")
                .count(),
            0
        );
    }
}
