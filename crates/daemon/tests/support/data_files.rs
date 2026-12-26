//! Where a text stands under a daemon's data root: in which files, and in which tables of a store.

use std::path::{Path, PathBuf};

/// For each of `needles`, the regular files under the data root `root` that hold its bytes, by their paths below the root.
/// The daemon runs meanwhile, so a file that is gone by its read is passed over; any other failure to read fails.
pub fn holding(root: &Path, needles: &[&str]) -> Vec<Vec<String>> {
    fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).expect("a directory of the data root") {
            let entry = entry.expect("a directory entry");
            let kind = entry.file_type().expect("the entry's kind");
            if kind.is_dir() {
                walk(&entry.path(), files);
            } else if kind.is_file() {
                files.push(entry.path());
            } else {
                assert!(!kind.is_symlink(), "{:?} is a link", entry.path());
            }
        }
    }
    let mut files = Vec::new();
    walk(root, &mut files);
    files.sort();
    let mut holding = vec![Vec::new(); needles.len()];
    for file in files {
        let bytes = match std::fs::read(&file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => panic!("{} was not read: {error}", file.display()),
        };
        let below = file.strip_prefix(root).expect("below the root");
        for (holding, needle) in holding.iter_mut().zip(needles) {
            if (bytes.windows(needle.len())).any(|window| window == needle.as_bytes()) {
                holding.push(below.to_string_lossy().into_owned());
            }
        }
    }
    holding
}

/// The tables of `store` with the count of their rows that hold `needle` in a
/// column, for each table that has one.
pub fn rows_holding(store: &rusqlite::Connection, needle: &str) -> Vec<(String, i64)> {
    let names = |sql: &str| -> Vec<String> {
        let mut statement = store.prepare(sql).expect("a query of the schema");
        let rows = statement.query_map([], |row| row.get::<_, String>(0));
        (rows.expect("the schema's rows"))
            .map(|name| name.expect("a name"))
            .collect()
    };
    let mut holding = Vec::new();
    for table in names("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name") {
        let columns = names(&format!("SELECT name FROM pragma_table_info('{table}')"));
        let tests: Vec<String> = (columns.iter())
            .map(|column| format!("instr(CAST(\"{column}\" AS TEXT), ?1) > 0"))
            .collect();
        let sql = format!(
            "SELECT count(*) FROM \"{table}\" WHERE {}",
            tests.join(" OR ")
        );
        let count = store.query_row(&sql, [needle], |row| row.get(0));
        let count: i64 = count.expect("a count of the table's rows");
        if count > 0 {
            holding.push((table, count));
        }
    }
    holding
}
