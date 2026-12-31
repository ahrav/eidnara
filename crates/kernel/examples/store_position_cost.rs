//! The cost of the position of `store_position.rs`, measured by the outside seat h458. It is no part of the product
//! and no check runs it: a timing harness of one operation, kept on the seat's own branch.
//!
//! `store_position_cost <scratch directory> <commits>...` makes, for each count, a file that holds `commit_log` and
//! `kernel_format_marker` as the Kernel store's schema declares them, with one row a commit of the shape that a
//! seeded memory leaves (a 64-character transaction id, a 129-character operation key, a 64-character request
//! digest), and prints one line a count: the bytes of the file, then for seven runs each the least, the median and
//! the greatest time in microseconds of (a) the chain over every commit on a new connection, (b) the chain over the
//! last 1,000 commits from a kept value, and (c) the read of the transaction id at one position.

use std::path::Path;
use std::time::Instant;

use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

const COMMIT_LOG: &str = "CREATE TABLE commit_log(commit_seq INTEGER PRIMARY KEY AUTOINCREMENT,transaction_id TEXT NOT NULL UNIQUE,writer_epoch INTEGER NOT NULL,producer TEXT NOT NULL,operation_key TEXT NOT NULL,request_digest TEXT NOT NULL,recorded_at INTEGER NOT NULL,actor TEXT NOT NULL,cause TEXT NOT NULL) STRICT;
CREATE UNIQUE INDEX idx_commit_operation ON commit_log(producer,operation_key);
CREATE TABLE kernel_format_marker(singleton INTEGER PRIMARY KEY CHECK(singleton=1),format_epoch INTEGER NOT NULL,database_incarnation_id TEXT NOT NULL CHECK(length(database_incarnation_id)=32),schema_digest TEXT NOT NULL CHECK(length(schema_digest)=64),created_at INTEGER NOT NULL,marker_digest TEXT NOT NULL CHECK(length(marker_digest)=64)) STRICT;";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn digest_of(tag: &str, number: i64) -> String {
    hex(&Sha256::new()
        .chain_update(tag.as_bytes())
        .chain_update(number.to_be_bytes())
        .finalize())
}

fn make(path: &Path, commits: i64) -> rusqlite::Result<()> {
    let _ = std::fs::remove_file(path);
    let mut connection = Connection::open(path)?;
    connection.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=OFF;")?;
    connection.execute_batch(COMMIT_LOG)?;
    connection.execute(
        "INSERT INTO kernel_format_marker VALUES(1,1,?1,?2,0,?2)",
        (
            &digest_of("incarnation", commits)[..32],
            digest_of("schema", 0),
        ),
    )?;
    let transaction = connection.transaction()?;
    {
        let mut insert = transaction.prepare(
            "INSERT INTO commit_log(transaction_id,writer_epoch,producer,operation_key,request_digest,recorded_at,actor,cause) VALUES(?1,1,'plugin',?2,?3,?4,'portable-seeder','portable_seed')",
        )?;
        for number in 1..=commits {
            let key = format!("{}:{}", digest_of("scope", 0), digest_of("key", number));
            insert.execute((
                digest_of("transaction", number),
                key,
                digest_of("request", number),
                1_798_736_863_000_i64 + number,
            ))?;
        }
    }
    transaction.commit()?;
    connection.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
}

fn chain(connection: &Connection, after: i64, mut value: [u8; 32]) -> rusqlite::Result<[u8; 32]> {
    let mut statement = connection.prepare(
        "SELECT commit_seq,transaction_id FROM commit_log WHERE commit_seq>?1 ORDER BY commit_seq",
    )?;
    let mut rows = statement.query([after])?;
    while let Some(row) = rows.next()? {
        let (seq, tx): (i64, String) = (row.get(0)?, row.get(1)?);
        value = Sha256::new()
            .chain_update(value)
            .chain_update(seq.to_be_bytes())
            .chain_update((tx.len() as u64).to_be_bytes())
            .chain_update(tx.as_bytes())
            .finalize()
            .into();
    }
    Ok(value)
}

/// The least, the median and the greatest of seven runs, in microseconds.
fn seven(mut run: impl FnMut() -> rusqlite::Result<()>) -> rusqlite::Result<[u128; 3]> {
    let mut times = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        run()?;
        times.push(start.elapsed().as_micros());
    }
    times.sort_unstable();
    Ok([times[0], times[3], times[6]])
}

fn measure(directory: &Path, commits: i64) -> rusqlite::Result<()> {
    let path = directory.join(format!("commits-{commits}.sqlite"));
    make(&path, commits)?;
    let bytes = std::fs::metadata(&path).map(|file| file.len()).unwrap_or(0);
    let open = || Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY);
    let whole = seven(|| chain(&open()?, 0, [0; 32]).map(drop))?;
    let connection = open()?;
    let tail = seven(|| chain(&connection, (commits - 1_000).max(0), [0; 32]).map(drop))?;
    let point = seven(|| {
        connection
            .query_row(
                "SELECT transaction_id FROM commit_log WHERE commit_seq=?1",
                [commits / 2 + 1],
                |row| row.get::<_, String>(0),
            )
            .map(drop)
    })?;
    println!(
        "commits={commits} file_bytes={bytes} whole_chain_us={whole:?} tail_1000_us={tail:?} point_us={point:?}"
    );
    std::fs::remove_file(&path).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn main() -> std::process::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some((directory, counts)) = arguments.split_first() else {
        eprintln!("usage: store_position_cost <scratch directory> <commits>...");
        return std::process::ExitCode::from(2);
    };
    for count in counts {
        let Ok(commits) = count.parse::<i64>() else {
            eprintln!("store_position_cost: {count} is no count");
            return std::process::ExitCode::from(2);
        };
        if let Err(error) = measure(Path::new(directory), commits) {
            eprintln!("store_position_cost: {error}");
            return std::process::ExitCode::from(1);
        }
    }
    std::process::ExitCode::SUCCESS
}
