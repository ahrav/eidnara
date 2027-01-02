//! Where a planted value stands under a daemon's data root: in which files and names, and in which cells of a store.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use aho_corasick::AhoCorasick;
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use sha2::Digest as _;

/// The most bytes that a cell may inflate to: the memory store's own bound on a payload that it deflates. A cell that
/// inflates past it fails the search, which could show no absence there.
pub const INFLATED_BOUND: usize = 2 * 1024 * 1024;

const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

/// Each place under `root` that holds `value` or the digest of it or of one of `texts`, the whole texts that it was sent
/// in, as one line: the entry's path below the root, where in it, and the needle's form. The form is `value`, or
/// `hex digest` or `raw digest` for the lowercase hex or the 32 bytes of a SHA-256. Where in it is
/// - `name`, the name of a file or directory; an artifact's digest is one name with its directory's, which holds the first
///   two of its digits;
/// - `bytes`, the bytes of a file;
/// - `cell <table>.<column>`, a cell of the SQLite store that a file is;
/// - `inflated cell <table>.<column>`, what such a cell inflates to as raw DEFLATE.
///
/// A daemon may run meanwhile, as [`files_holding`] says. Nothing is written below `root`: a store is opened read-only on
/// a copy of its bytes, its log's and its journal's in the temporary directory, which has to stand outside `root`, since
/// SQLite makes the log's index beside a store. A store that cannot be read there fails the scan.
///
/// The scan does not see a truncated or keyed digest, one in capitals, the terms of an index, a vector, the base64 of the
/// wire, a value that an escape breaks, or a compressed form other than a cell of raw DEFLATE. Of a deleted or replaced
/// row it sees what stands whole in the file's or the log's bytes, and no deflated text or text split across pages. It does
/// not see a value that two names spell together, and two names that are not UTF-8 can read as one place. In a cell or in
/// a file's bytes it does not see a digest that a separator splits, as the kernel writes an artifact's reference,
/// `objects/<two digits>/<the rest>`.
pub fn scan(root: &Path, value: &str, texts: &[&str]) -> Vec<String> {
    let mut needles = vec![("value", value.as_bytes().to_vec())];
    for text in [value].iter().chain(texts) {
        let digest = sha2::Sha256::digest(text);
        needles.push(("hex digest", format!("{digest:x}").into_bytes()));
        needles.push(("raw digest", digest.to_vec()));
    }
    let matcher = AhoCorasick::new(needles.iter().map(|(_, needle)| needle));
    let found = search(root, &matcher.expect("a matcher"), |file| {
        std::fs::read(file)
    });
    let places = found
        .into_iter()
        .map(|(needle, file, at)| format!("{file}: {at}: {}", needles[needle].0));
    places.collect::<BTreeSet<_>>().into_iter().collect()
}

/// For each of `needles`, the files and directories under the data root `root` that hold it as [`scan`] finds a value,
/// by their paths below the root. A store is one of them for what its log alone holds, and no digest is made of a needle.
pub fn holding(root: &Path, needles: &[&str]) -> Vec<Vec<String>> {
    files_holding(root, needles, |file| std::fs::read(file))
}

/// [`holding`], with the files' bytes as `read` reads them. A daemon may exchange or write a file meanwhile, so the files
/// are read again where one or a directory was gone, or where they are not as listed ahead of the read: 250 ms behind the
/// first such read, a second behind the second, and the third fails. Any other failure to read fails. A change that
/// leaves a file its length and the time of its last write is seen in a store alone, whose own file is read twice.
pub fn files_holding(
    root: &Path,
    needles: &[&str],
    read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
) -> Vec<Vec<String>> {
    let matcher = AhoCorasick::new(needles).expect("a matcher");
    let mut holding = vec![Vec::new(); needles.len()];
    for (needle, file, _) in search(root, &matcher, read) {
        if holding[needle].last() != Some(&file) {
            holding[needle].push(file);
        }
    }
    holding
}

/// Each needle of `matcher` that stands under `root`, by its number, with the file and the place in it.
fn search(
    root: &Path,
    matcher: &AhoCorasick,
    read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
) -> Vec<(usize, String, String)> {
    let entries = contents(root, read);
    let mut found = Vec::new();
    for (path, bytes) in &entries {
        let below = path.strip_prefix(root).expect("below the root");
        let file = below.to_string_lossy().into_owned();
        let mut names = below.iter().rev().map(OsStr::as_encoded_bytes);
        let name = names.next().expect("a name");
        let directory = names.next().unwrap_or_default();
        let is_hex = |name: &[u8]| name.iter().all(|byte| b"0123456789abcdef".contains(byte));
        let is_artifact =
            (directory.len(), name.len()) == (2, 62) && is_hex(directory) && is_hex(name);
        let ahead = if is_artifact { directory } else { b"" };
        // A needle stands in the name, or is the whole digest that the two names are.
        for hit in matcher.find_overlapping_iter(&[ahead, name].concat()) {
            if hit.start() >= ahead.len() || hit.len() == 64 {
                found.push((hit.pattern().as_usize(), file.clone(), "name".to_owned()));
            }
        }
        let Some(bytes) = bytes else { continue };
        let whole = needles_in(matcher, bytes).into_iter();
        found.extend(whole.map(|needle| (needle, file.clone(), "bytes".to_owned())));
        if bytes.starts_with(SQLITE_HEADER) {
            let hits = copied(path, &entries).and_then(|(_copy, store)| cells(&store, matcher));
            let hits = hits.unwrap_or_else(|error| panic!("the store {file}: {error}"));
            found.extend((hits.into_iter()).map(|hit| (hit.needle, file.clone(), hit.at)));
        }
    }
    found
}

/// The needles that stand in `bytes`, each once.
fn needles_in(matcher: &AhoCorasick, bytes: &[u8]) -> BTreeSet<usize> {
    let hits = matcher.find_overlapping_iter(bytes);
    hits.map(|hit| hit.pattern().as_usize()).collect()
}

/// The entries below `root`, a regular file with its bytes, as they stood at one time by [`listing`].
fn contents(
    root: &Path,
    read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    // What one pass read, or where the files changed under it.
    let pass = || {
        let files = listing(root)?;
        let mut contents = BTreeMap::new();
        for (file, regular) in &files {
            let bytes = match regular.map(|_| read(file)).transpose() {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == ErrorKind::NotFound => return Err(file.clone()),
                Err(error) => panic!("{} was not read: {error}", file.display()),
            };
            contents.insert(file.clone(), bytes);
        }
        // Equal bytes ahead of the log's read and behind it: no checkpoint moved a row from the log meanwhile.
        let stands = |(file, bytes): (&PathBuf, &Option<Vec<u8>>)| match bytes {
            Some(bytes) if bytes.starts_with(SQLITE_HEADER) => {
                read(file).is_ok_and(|again| again == *bytes)
            }
            _ => true,
        };
        if contents.iter().all(stands) && listing(root)? == files {
            Ok(contents)
        } else {
            Err(root.to_path_buf())
        }
    };
    let mut changed = Vec::new();
    for wait_ms in [0, 250, 1_000] {
        // A daemon that builds a projection writes for longer than a pass takes.
        std::thread::sleep(Duration::from_millis(wait_ms));
        match pass() {
            Ok(contents) => return contents,
            Err(place) => changed.push(place),
        }
    }
    panic!("the files changed under each of three passes, at {changed:?}")
}

/// The entries below `directory`, a regular file with its length and the time of its last write, or the entry that was
/// gone by its listing. A link fails.
pub fn listing(directory: &Path) -> Result<BTreeMap<PathBuf, Option<(u64, SystemTime)>>, PathBuf> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(directory.to_path_buf()),
        Err(error) => panic!("{} was not listed: {error}", directory.display()),
    };
    let mut files = BTreeMap::new();
    for entry in entries {
        let entry = entry.expect("a directory entry");
        let kind = entry.file_type().expect("the entry's kind");
        if kind.is_dir() {
            files.append(&mut listing(&entry.path())?);
            files.insert(entry.path(), None);
        } else if kind.is_file() {
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == ErrorKind::NotFound => return Err(entry.path()),
                Err(error) => panic!("{:?} was not looked at: {error}", entry.path()),
            };
            let written = metadata.modified().expect("the time of a write");
            files.insert(entry.path(), Some((metadata.len(), written)));
        } else {
            assert!(!kind.is_symlink(), "{:?} is a link", entry.path());
            files.insert(entry.path(), None);
        }
    }
    Ok(files)
}

/// The directory of a copy of the store at `path` and a read-only connection to the copy, which is dropped first. A journal that a write left
/// behind is copied too, so that a store with a write half done fails to open.
fn copied(
    path: &Path,
    entries: &BTreeMap<PathBuf, Option<Vec<u8>>>,
) -> rusqlite::Result<(tempfile::TempDir, Connection)> {
    let copy = tempfile::tempdir().expect("a directory for the copy");
    for part in ["", "-wal", "-journal"] {
        let mut beside = path.as_os_str().to_owned();
        beside.push(part);
        if let Some(Some(bytes)) = entries.get(Path::new(&beside)) {
            std::fs::write(copy.path().join(format!("store{part}")), bytes).expect("the copy");
        }
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
    Connection::open_with_flags(copy.path().join("store"), flags).map(|store| (copy, store))
}

pub fn tables(store: &Connection) -> rusqlite::Result<Vec<String>> {
    let sql = "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name";
    let mut statement = store.prepare(sql)?;
    statement.query_map([], |row| row.get(0))?.collect()
}

/// A needle, by its number, in a cell of a store, with the cell's row, by its table and its number there, and its place.
struct Hit {
    needle: usize,
    row: (String, i64),
    at: String,
}

/// Each needle in a cell of `store`, the cells of its schema among them. A number is read as the text SQLite casts it to.
fn cells(store: &Connection, matcher: &AhoCorasick) -> rusqlite::Result<Vec<Hit>> {
    let mut found = Vec::new();
    for table in (tables(store)?.into_iter()).chain(["sqlite_master".to_owned()]) {
        let quoted = table.replace('"', "\"\"");
        let mut statement = store.prepare(&format!("SELECT * FROM main.\"{quoted}\""))?;
        let columns = statement.column_names().into_iter();
        let columns: Vec<String> = columns.map(|name| format!("cell {table}.{name}")).collect();
        let mut rows = statement.query([])?;
        let mut row = 0;
        while let Some(values) = rows.next()? {
            for (index, cell) in columns.iter().enumerate() {
                let mut search = |kind: &str, bytes: &[u8]| {
                    found.extend(needles_in(matcher, bytes).into_iter().map(|needle| Hit {
                        needle,
                        row: (table.clone(), row),
                        at: format!("{kind}{cell}"),
                    }));
                };
                match values.get_ref(index)? {
                    ValueRef::Null => {}
                    ValueRef::Text(text) => search("", text),
                    ValueRef::Blob(blob) => {
                        search("", blob);
                        search("inflated ", &inflated(cell, blob));
                    }
                    ValueRef::Integer(number) => search("", number.to_string().as_bytes()),
                    ValueRef::Real(number) => {
                        let text = store.query_row("SELECT CAST(?1 AS TEXT)", [number], |row| {
                            row.get::<_, String>(0)
                        })?;
                        search("", text.as_bytes());
                    }
                }
            }
            row += 1;
        }
    }
    Ok(found)
}

/// What the `bytes` of `cell` inflate to as raw DEFLATE: nothing for most that no writer deflated, what stands ahead of the
/// end for a stream cut short, and for a corrupt one at most what stands well ahead of the fault.
fn inflated(cell: &str, bytes: &[u8]) -> Vec<u8> {
    let mut inflated = Vec::new();
    let bound = INFLATED_BOUND as u64;
    let _ = (flate2::read::DeflateDecoder::new(bytes).take(bound + 1)).read_to_end(&mut inflated);
    assert!(
        inflated.len() <= INFLATED_BOUND,
        "the {cell} inflates past {INFLATED_BOUND} bytes"
    );
    inflated
}

/// The tables of `store` with the count of their rows that hold `needle` in a cell, plain or inflated, for each table
/// that has one, all as of one commit of the store. A store with no table fails, since a search of it shows nothing.
pub fn rows_holding(store: &Connection, needle: &str) -> Vec<(String, i64)> {
    let read = (store.unchecked_transaction()).expect("one read of the store");
    assert!(
        !tables(&read).expect("the store's tables").is_empty(),
        "the store {} holds no table",
        store.path().unwrap_or_default()
    );
    let matcher = AhoCorasick::new([needle]).expect("a matcher");
    let hits = cells(&read, &matcher).expect("the store's cells");
    let rows: BTreeSet<_> = hits.into_iter().map(|hit| hit.row).collect();
    let mut counts = BTreeMap::new();
    for (table, _) in rows {
        *counts.entry(table).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}
