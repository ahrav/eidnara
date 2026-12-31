//! Prototype of the outside seat h458 (explore, fields; statement O2.1). It is no part of the product.
//!
//! A store's position, as a database names a replication position: which store, how far, and by which history.
//! The Kernel store already keeps the three parts. `kernel_format_marker.database_incarnation_id` names the store,
//! `commit_log.commit_seq` says how far, and `commit_log.transaction_id` (a SHA-256 of producer, operation key and
//! request digest) names each commit. The position chains the transaction ids, as a version control system chains
//! its commits, so that two stores that reach one sequence number by two histories have two positions.
//!
//! ```text
//! store   = the first 32 hexadecimal characters of SHA-256("eidnara.store.position.id.v0\0" ‖ incarnation)
//! chain_0 = SHA-256("eidnara.store.position.chain.v0\0" ‖ incarnation)
//! chain_i = SHA-256(chain_(i-1) ‖ commit_seq_i as 8 big-endian bytes ‖ the length of transaction_id_i as 8 ‖ it)
//! ```
//!
//! `position <kernel.sqlite>` prints the store's position at its tip. `check <kernel.sqlite> <store> <seq> <tx>
//! <chain>` holds a position that a host kept against the store and prints the verdict of three checks:
//! `id_position` (the store's id and a sequence number that is not lower, the check that seat h454 proposed),
//! `id_position_tx` (the same and the transaction id at the kept sequence number) and `chain` (the chained digest at
//! the kept sequence number). The file is opened read-only and nothing is written.

use std::process::ExitCode;

use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

const ID_TAG: &[u8] = b"eidnara.store.position.id.v0\0";
const CHAIN_TAG: &[u8] = b"eidnara.store.position.chain.v0\0";

/// What a host keeps of a store beside the keys and revisions it saves.
struct Position {
    store: String,
    seq: i64,
    tx: String,
    chain: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn open(path: &str) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
}

fn incarnation(connection: &Connection) -> rusqlite::Result<String> {
    connection.query_row(
        "SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1",
        [],
        |row| row.get(0),
    )
}

fn store_id(incarnation: &str) -> String {
    let digest = Sha256::new()
        .chain_update(ID_TAG)
        .chain_update(incarnation.as_bytes())
        .finalize();
    hex(&digest[..16])
}

fn chain_start(incarnation: &str) -> [u8; 32] {
    Sha256::new()
        .chain_update(CHAIN_TAG)
        .chain_update(incarnation.as_bytes())
        .finalize()
        .into()
}

fn chain_step(previous: &[u8; 32], seq: i64, tx: &str) -> [u8; 32] {
    Sha256::new()
        .chain_update(previous)
        .chain_update(seq.to_be_bytes())
        .chain_update((tx.len() as u64).to_be_bytes())
        .chain_update(tx.as_bytes())
        .finalize()
        .into()
}

/// The chain over every commit behind `after` and at or before `through`, started from `value`: the last sequence
/// number and transaction id it read, and the chain there.
fn walk(
    connection: &Connection,
    after: i64,
    through: i64,
    mut value: [u8; 32],
) -> rusqlite::Result<(i64, String, [u8; 32])> {
    let mut statement = connection.prepare(
        "SELECT commit_seq,transaction_id FROM commit_log WHERE commit_seq>?1 AND commit_seq<=?2 ORDER BY commit_seq",
    )?;
    let mut rows = statement.query([after, through])?;
    let (mut last_seq, mut last_tx) = (after, String::new());
    while let Some(row) = rows.next()? {
        let (seq, tx): (i64, String) = (row.get(0)?, row.get(1)?);
        value = chain_step(&value, seq, &tx);
        (last_seq, last_tx) = (seq, tx);
    }
    Ok((last_seq, last_tx, value))
}

fn position(connection: &Connection) -> rusqlite::Result<Position> {
    let incarnation = incarnation(connection)?;
    let (seq, tx, chain) = walk(connection, 0, i64::MAX, chain_start(&incarnation))?;
    Ok(Position {
        store: store_id(&incarnation),
        seq,
        tx,
        chain: hex(&chain),
    })
}

fn print(position: &Position) {
    println!(
        "{{\"store\":\"{}\",\"seq\":{},\"tx\":\"{}\",\"chain\":\"{}\"}}",
        position.store, position.seq, position.tx, position.chain
    );
}

/// The three checks of a kept position against the store behind `connection`.
fn check(connection: &Connection, kept: &Position) -> rusqlite::Result<[&'static str; 3]> {
    let incarnation = incarnation(connection)?;
    if store_id(&incarnation) != kept.store {
        return Ok(["other_store"; 3]);
    }
    let tip: i64 = connection.query_row(
        "SELECT coalesce(max(commit_seq),0) FROM commit_log",
        [],
        |row| row.get(0),
    )?;
    if tip < kept.seq {
        return Ok(["behind"; 3]);
    }
    let (seq, tx, chain) = walk(connection, 0, kept.seq, chain_start(&incarnation))?;
    let by_tx = if seq == kept.seq && tx == kept.tx {
        "continues"
    } else {
        "diverged"
    };
    let by_chain = if seq == kept.seq && hex(&chain) == kept.chain {
        "continues"
    } else {
        "diverged"
    };
    Ok(["continues", by_tx, by_chain])
}

fn run(arguments: &[String]) -> Result<(), String> {
    let failed = |error: rusqlite::Error| error.to_string();
    match arguments {
        [command, path] if command == "position" => {
            print(&position(&open(path).map_err(failed)?).map_err(failed)?);
            Ok(())
        }
        [command, path, store, seq, tx, chain] if command == "check" => {
            let kept = Position {
                store: store.clone(),
                seq: seq.parse().map_err(|_| "seq is no integer".to_owned())?,
                tx: tx.clone(),
                chain: chain.clone(),
            };
            let connection = open(path).map_err(failed)?;
            let [id_position, id_position_tx, by_chain] = check(&connection, &kept).map_err(failed)?;
            println!(
                "{{\"id_position\":\"{id_position}\",\"id_position_tx\":\"{id_position_tx}\",\"chain\":\"{by_chain}\"}}"
            );
            Ok(())
        }
        _ => Err(
            "usage: store_position position <kernel.sqlite> | check <kernel.sqlite> <store> <seq> <tx> <chain>"
                .to_owned(),
        ),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("store_position: {message}");
            ExitCode::from(2)
        }
    }
}
