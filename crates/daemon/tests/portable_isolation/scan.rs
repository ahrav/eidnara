//! The tests of the scan of a data home, [`scan`], on stores and directories that each test writes. The planted value
//! is made up and stands in no message of anyone.

use std::io::Write as _;
use std::panic::AssertUnwindSafe;
use std::path::Path;

use flate2::{Compression, write::DeflateEncoder};
use rusqlite::Connection;

use super::harness::failure;
use super::support::data_files::{INFLATED_BOUND, holding, listing, rows_holding, scan};
use super::support::data_root::contents;
use super::support::gateway_process::private_dir;

const VALUE: &str = "a made up vermilion lantern";
const TEXT: &str = "the harbor log says a made up vermilion lantern hangs by the gate";

fn deflated(text: &str) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(text.as_bytes()).expect("the text");
    encoder.finish().expect("a deflated text")
}

/// A store whose name does not say what it is, as the memory store's `store.db` does not.
fn store(root: &Path) -> Connection {
    Connection::open(root.join("store")).expect("a store")
}

/// The places that `scan` finds, each with the needle's form, by the test that plants them: the one table that the same
/// scan in another language holds too.
const PLACES: [(u8, &str); 12] = [
    (1, "store: inflated cell pending.payload: value"),
    (2, "store: bytes: hex digest"),
    (2, "store: bytes: raw digest"),
    (2, "store: cell cited.text_hex: hex digest"),
    (2, "store: cell cited.text_raw: raw digest"),
    (2, "store: cell cited.value_hex: hex digest"),
    (2, "store: cell cited.value_raw: raw digest"),
    (3, "store: cell fresh.text: value"),
    (3, "store: cell settled.text: value"),
    (
        4,
        "5e/52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b: name: hex digest",
    ),
    (4, "a made up vermilion lantern.txt: name: value"),
    (4, "a made up vermilion lantern: name: value"),
];

fn places(test: u8) -> Vec<&'static str> {
    let rows = PLACES.iter().filter(|(of, _)| *of == test);
    rows.map(|(_, place)| *place).collect()
}

/// `printf '%s' "$VALUE" | sha256sum`, and the same of [`TEXT`].
const VALUE_DIGEST: &str = "2a25bf17ff4f0e0df85ad0f22e0b15c27cc0083638f0b72adfb02356e40fd2dd";
const TEXT_DIGEST: &str = "5e52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b";

/// The scan of `root` for [`VALUE`], sent in [`TEXT`], which leaves every entry below the root as it stood.
fn scanned(root: &Path) -> Vec<String> {
    let before = (listing(root), contents(root));
    let found = scan(root, VALUE, &[TEXT]);
    assert_eq!((listing(root), contents(root)), before, "the scan wrote");
    found
}

/// A text deflated as the memory store deflates a payload stands in a cell of a store that no process has open. A search
/// that inflates nothing finds it nowhere, and one that opens the store in its place leaves a log beside it. The two
/// searches by their older names find the cell too. A cell that inflates past the bound fails the scan, and one of the
/// bound's length does not.
#[test]
fn the_scan_finds_a_value_in_a_deflated_cell() {
    let root = private_dir();
    let pending = store(root.path());
    let made = "PRAGMA journal_mode = WAL; CREATE TABLE pending(payload BLOB)";
    pending.execute_batch(made).expect("a table");
    let put = |payload: Vec<u8>| {
        let put = pending.execute("INSERT INTO pending VALUES (?1)", [payload]);
        put.expect("a row");
    };
    put(deflated(TEXT));
    put(deflated(&"a".repeat(INFLATED_BOUND)));
    assert_eq!(rows_holding(&pending, VALUE), [("pending".to_owned(), 1)]);
    put(deflated(&"a".repeat(INFLATED_BOUND + 1)));
    let past = failure(AssertUnwindSafe(|| {
        scan(root.path(), VALUE, &[]);
    }));
    assert!(past.contains("inflates past 2097152 bytes"), "{past}");
    let taken = pending.execute("DELETE FROM pending WHERE rowid = 3", []);
    assert_eq!(taken, Ok(1));
    pending.close().expect("the store closes");
    assert_eq!(scanned(root.path()), places(1));
    assert_eq!(holding(root.path(), &[VALUE]), [["store"]]);
}

/// Cells hold the digest of the value and that of a longer text around it, as hex behind another word and as 32 raw
/// bytes, which inflate to nothing. A scan that hashes the value alone, or the text alone, misses two of the four. The
/// searches by their older names make no digest of a needle. A store beside a journal, which a write half done leaves,
/// fails the scan.
#[test]
fn the_scan_finds_the_digest_of_a_carrying_text() {
    let root = private_dir();
    let store = store(root.path());
    let digests = format!(
        "CREATE TABLE cited(text_hex TEXT, text_raw BLOB, value_hex TEXT, value_raw BLOB);
         INSERT INTO cited VALUES ('sha256:{TEXT_DIGEST}', unhex('{TEXT_DIGEST}'),
                                   'sha256:{VALUE_DIGEST}', unhex('{VALUE_DIGEST}'))"
    );
    store.execute_batch(&digests).expect("a row of digests");
    assert_eq!(scanned(root.path()), places(2));
    assert_eq!(rows_holding(&store, VALUE), []);
    assert_eq!(holding(root.path(), &[VALUE]), [Vec::<String>::new()]);
    std::fs::write(root.path().join("store-journal"), "a journal").expect("a journal");
    let half_done = failure(AssertUnwindSafe(|| {
        scan(root.path(), VALUE, &[]);
    }));
    assert!(half_done.starts_with("the store store: "), "{half_done}");
}

/// Two long texts are kept on overflow pages, and the value stands across the end of one in each, so the file's bytes
/// hold it nowhere whole. In a page of 4,096 bytes the text's first 485 stand beside the row and each overflow page takes
/// 4,092 behind the four that name the next, so the first of them ends at the text's byte 4,577. The second text's row
/// stands in the log alone, which its first words show. A scan of the files' bytes finds neither text's value, and one
/// that reads the store without its log misses the second.
#[test]
fn the_scan_finds_a_value_that_only_a_cell_shows() {
    let root = private_dir();
    let store = store(root.path());
    let long = |first: &str| format!("{first:a<4567}{VALUE}{:a<4075}", "");
    let put = |table: &str, text: String| {
        let put = store.execute(&format!("INSERT INTO {table} VALUES (?1)"), [text]);
        put.expect("a row");
    };
    let settled = "PRAGMA page_size = 4096; CREATE TABLE settled(text TEXT)";
    store.execute_batch(settled).expect("a table");
    put("settled", long(""));
    let log =
        "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0; CREATE TABLE fresh(text TEXT)";
    store.execute_batch(log).expect("a table in the log");
    put("fresh", long("in the log alone"));
    let first = holding(root.path(), &["in the log alone"]);
    assert_eq!(first, [["store", "store-wal"]]);
    let bytes = std::fs::read(root.path().join("store")).expect("the store's bytes");
    assert!(!String::from_utf8_lossy(&bytes).contains("in the log alone"));
    assert_eq!(scanned(root.path()), places(3));
}

/// The value stands in the names of a file and of a directory, and the digest of a text in a file's and its
/// directory's together, as the kernel names an artifact. A file in the named directory is no place of its own. A scan of
/// what the files hold finds none of them. A link fails the scan.
#[test]
fn the_scan_finds_a_value_in_a_file_name() {
    let root = private_dir();
    std::fs::write(root.path().join(format!("{VALUE}.txt")), "").expect("a file");
    std::fs::create_dir(root.path().join(VALUE)).expect("a directory");
    std::fs::write(root.path().join(VALUE).join("other"), "").expect("a file");
    let (directory, name) = TEXT_DIGEST.split_at(2);
    std::fs::create_dir(root.path().join(directory)).expect("a directory");
    std::fs::write(root.path().join(directory).join(name), "").expect("a file");
    assert_eq!(scanned(root.path()), places(4));
    std::os::unix::fs::symlink("5e", root.path().join("link")).expect("a link");
    let linked = failure(AssertUnwindSafe(|| {
        scan(root.path(), VALUE, &[]);
    }));
    assert!(linked.contains("is a link"), "{linked}");
}
