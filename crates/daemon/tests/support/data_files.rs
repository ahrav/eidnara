//! Where a text stands under a daemon's data root: in which files, and in which tables of a store.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// For each of `needles`, the regular files under the data root `root` that hold its bytes, by their paths below the
/// root.
pub fn holding(root: &Path, needles: &[&str]) -> Vec<Vec<String>> {
    files_holding(root, needles, |file| std::fs::read(file))
}

/// For each of `needles`, the regular files below `root` that hold its bytes, by their paths below it, as `read` reads
/// them. A daemon may exchange or write a file meanwhile, so a pass is made again in which a file or a directory was
/// gone, or behind which the files are not as it listed them, and the third such pass fails; any other failure to read
/// fails. A change that leaves a file its length and the time of its last write is not seen.
pub fn files_holding(
    root: &Path,
    needles: &[&str],
    read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
) -> Vec<Vec<String>> {
    // What one pass found, or where the files changed under it.
    let pass = || {
        let files = listing(root)?;
        let mut holding = vec![Vec::new(); needles.len()];
        for file in files.keys() {
            let bytes = match read(file) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == ErrorKind::NotFound => return Err(file.clone()),
                Err(error) => panic!("{} was not read: {error}", file.display()),
            };
            let below = file.strip_prefix(root).expect("below the root");
            for (holding, needle) in holding.iter_mut().zip(needles) {
                if (bytes.windows(needle.len())).any(|window| window == needle.as_bytes()) {
                    holding.push(below.to_string_lossy().into_owned());
                }
            }
        }
        if listing(root)? == files {
            Ok(holding)
        } else {
            Err(root.to_path_buf())
        }
    };
    let mut changed = Vec::new();
    while changed.len() < 3 {
        match pass() {
            Ok(holding) => return holding,
            Err(place) => changed.push(place),
        }
    }
    panic!("the files changed under each of three passes, at {changed:?}")
}

/// The regular files below `directory`, each with its length and the time of its last write, or the entry that was gone
/// by its listing. A link fails.
pub fn listing(directory: &Path) -> Result<BTreeMap<PathBuf, (u64, SystemTime)>, PathBuf> {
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
        } else if kind.is_file() {
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == ErrorKind::NotFound => return Err(entry.path()),
                Err(error) => panic!("{:?} was not looked at: {error}", entry.path()),
            };
            let written = metadata.modified().expect("the time of a write");
            files.insert(entry.path(), (metadata.len(), written));
        } else {
            assert!(!kind.is_symlink(), "{:?} is a link", entry.path());
        }
    }
    Ok(files)
}

/// The tables of `store` with the count of their rows that hold `needle` in a column, for each table that has one, all
/// as of one commit of the store. A store with no table fails, since a search of it shows nothing.
pub fn rows_holding(store: &rusqlite::Connection, needle: &str) -> Vec<(String, i64)> {
    let read = store
        .unchecked_transaction()
        .expect("one read of the store");
    let names = |sql: &str| -> Vec<String> {
        let mut statement = read.prepare(sql).expect("a query of the schema");
        let rows = statement.query_map([], |row| row.get::<_, String>(0));
        (rows.expect("the schema's rows"))
            .map(|name| name.expect("a name"))
            .collect()
    };
    let tables = names("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name");
    assert!(
        !tables.is_empty(),
        "the store {} holds no table",
        store.path().unwrap_or_default()
    );
    let mut holding = Vec::new();
    for table in tables {
        let columns = names(&format!("SELECT name FROM pragma_table_info('{table}')"));
        let tests: Vec<String> = (columns.iter())
            .map(|column| format!("instr(CAST(\"{column}\" AS TEXT), ?1) > 0"))
            .collect();
        let sql = format!(
            "SELECT count(*) FROM \"{table}\" WHERE {}",
            tests.join(" OR ")
        );
        let count = read.query_row(&sql, [needle], |row| row.get(0));
        let count: i64 = count.expect("a count of the table's rows");
        if count > 0 {
            holding.push((table, count));
        }
    }
    holding
}
