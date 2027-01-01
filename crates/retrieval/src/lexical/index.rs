//! `lexical` stores one row per live occurrence.
//! A tombstone deletes its lexical row in the invalidation transaction.

use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

use rusqlite::{OptionalExtension, params};
use storage::GuardedConn;

use super::{Analysis, LexicalBounds, analyze};
use crate::{ProjectionError, QueryRow};

pub const OCCURRENCE_ID_COLUMN: &str = "occurrence_id";

/// Candidate rowids per occurrence: one per sixty-four-bit word of its identifier.
pub const ROWID_WORDS: usize = 4;

/// The low bits of a rowid that an identifier word fills; a project's digest fills the bits above them.
const PLACE_BITS: u32 = 31;

/// Every rowid the lexical rows of the project `project_digest` may take: the digest's first thirty-two bits over all low thirty-one bits. Two projects whose digests share those bits share the range.
/// `None` for anything but sixty-four hex digits.
#[must_use]
pub fn project_rowids(project_digest: &str) -> Option<RangeInclusive<i64>> {
    let prefix = is_digest(project_digest).then(|| &project_digest[..8])?;
    let first = i64::from(u32::from_str_radix(prefix, 16).ok()?) << PLACE_BITS;
    Some(first..=first | ((1 << PLACE_BITS) - 1))
}

fn is_digest(value: &str) -> bool {
    value.len() == 16 * ROWID_WORDS && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The rowids the lexical row of a hex occurrence identifier may take, one for each of its four sixty-four-bit words in identifier order: the word's low bits inside [`project_rowids`], or for a row with no project the word with the sign bit set, below every project's range.
/// The first unheld one determines the rowid, so placement depends on the project, the identifier, and which other live occurrences hold one of the same rowids.
/// `None` where either is anything but sixty-four hex digits.
#[must_use]
pub fn rowids(project_digest: Option<&str>, occurrence_id: &str) -> Option<[i64; ROWID_WORDS]> {
    if !is_digest(occurrence_id) {
        return None;
    }
    let range = match project_digest {
        Some(digest) => project_rowids(digest)?,
        None => i64::MIN..=-1,
    };
    let mut words = [0i64; ROWID_WORDS];
    for (word, digits) in words.iter_mut().zip(occurrence_id.as_bytes().chunks(16)) {
        let bits = u64::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?;
        // The start of a range holds the bits that every rowid in it shares, and its end holds those and every bit that varies.
        *word = range.start() | (bits.cast_signed() & range.end());
    }
    Some(words)
}

/// The first of [`rowids`]: where the row sits when no other occurrence holds that rowid.
#[must_use]
pub fn rowid(project_digest: Option<&str>, occurrence_id: &str) -> Option<i64> {
    rowids(project_digest, occurrence_id).map(|words| words[0])
}

/// The rowids of a stored occurrence, under the project its row names. The occurrence's row is written before its lexical row and removed after it.
fn keyed(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
) -> Result<[i64; ROWID_WORDS], ProjectionError> {
    let project_digest: Option<String> = conn
        .prepare_cached("SELECT project_digest FROM occurrences WHERE occurrence_id=?1")?
        .query_row([occurrence_id], |row| row.get(0))?;
    rowids(project_digest.as_deref(), occurrence_id).ok_or(ProjectionError::CorruptRow)
}

const WORDS_IN: &str = "rowid IN (?1,?2,?3,?4)";

/// Every atom has at least one byte, so `max_payload_bytes` also bounds `max_atoms`.
/// NUL is replaced with a space before analysis because the analyzer refuses it.
fn analyzed(payload: &str, max_payload_bytes: NonZeroUsize) -> Result<Analysis, ProjectionError> {
    Ok(analyze(
        &payload.replace('\0', " "),
        LexicalBounds {
            max_input_bytes: max_payload_bytes,
            max_atoms: max_payload_bytes,
        },
    )?)
}

fn same_text(analysis: &Analysis, original: &str, parts: &str) -> bool {
    analysis.original_text() == original && analysis.parts_text() == parts
}

/// Stores the row at the first of its rowids no other occurrence holds, unless the occurrence already has a row storing the text `payload` analyzes to; returns whether a row was written.
///
/// # Errors
///
/// If no keyed rowid is free, returns [`ProjectionError::LexicalRowidCollision`] listing the holders; an analyzer refusal is [`ProjectionError::Lexical`]; an existing row storing other text is [`ProjectionError::CorruptRow`].
pub(crate) fn insert(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
    payload: &str,
    max_payload_bytes: NonZeroUsize,
) -> Result<bool, ProjectionError> {
    let words = keyed(conn, occurrence_id)?;
    let analysis = analyzed(payload, max_payload_bytes)?;
    let mut held = conn.prepare_cached(&format!(
        "SELECT rowid, occurrence_id, original, parts FROM lexical WHERE {WORDS_IN}"
    ))?;
    let holders: Vec<(i64, String, String, String)> = held
        .query_map(words, |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    if let Some((_, _, original, parts)) = holders
        .iter()
        .find(|(_, holder, _, _)| holder == occurrence_id)
    {
        return if same_text(&analysis, original, parts) {
            Ok(false)
        } else {
            Err(ProjectionError::CorruptRow)
        };
    }
    let Some(rowid) = words
        .iter()
        .copied()
        .find(|word| holders.iter().all(|(held, ..)| held != word))
    else {
        return Err(ProjectionError::LexicalRowidCollision {
            occurrence_id: occurrence_id.to_string(),
            holders: words
                .iter()
                .filter_map(|word| {
                    holders
                        .iter()
                        .find(|(held, ..)| held == word)
                        .map(|(_, holder, ..)| holder.clone())
                })
                .collect(),
        });
    };
    conn.prepare_cached(
        "INSERT INTO lexical(rowid, original, parts, occurrence_id) VALUES (?1,?2,?3,?4)",
    )?
    .execute(params![
        rowid,
        analysis.original_text(),
        analysis.parts_text(),
        occurrence_id
    ])?;
    Ok(true)
}

pub(crate) fn delete(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
) -> Result<usize, ProjectionError> {
    let words = keyed(conn, occurrence_id)?;
    Ok(conn
        .prepare_cached(&format!(
            "DELETE FROM lexical WHERE {WORDS_IN} AND occurrence_id=?5"
        ))?
        .execute(params![
            words[0],
            words[1],
            words[2],
            words[3],
            occurrence_id
        ])?)
}

pub(crate) fn present(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
) -> Result<bool, ProjectionError> {
    let words = keyed(conn, occurrence_id)?;
    Ok(conn
        .prepare_cached(&format!(
            "SELECT EXISTS(SELECT 1 FROM lexical WHERE {WORDS_IN} AND occurrence_id=?5)"
        ))?
        .query_row(
            params![words[0], words[1], words[2], words[3], occurrence_id],
            |row| row.get(0),
        )?)
}

/// Whether the occurrence's row exists and stores the text `payload` analyzes to.
///
/// # Errors
///
/// A row storing other text is [`ProjectionError::CorruptRow`]; an analyzer refusal is [`ProjectionError::Lexical`].
pub(crate) fn stores(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
    payload: &str,
    max_payload_bytes: NonZeroUsize,
) -> Result<bool, ProjectionError> {
    let words = keyed(conn, occurrence_id)?;
    let stored: Option<(String, String)> = conn
        .prepare_cached(&format!(
            "SELECT original, parts FROM lexical WHERE {WORDS_IN} AND occurrence_id=?5"
        ))?
        .query_row(
            params![words[0], words[1], words[2], words[3], occurrence_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((original, parts)) = stored else {
        return Ok(false);
    };
    if same_text(&analyzed(payload, max_payload_bytes)?, &original, &parts) {
        Ok(true)
    } else {
        Err(ProjectionError::CorruptRow)
    }
}

/// Every live occurrence has exactly one lexical row, and every lexical row sits at one of its occurrence's rowids under its project and names a live occurrence.
/// Requires a consistent snapshot.
///
/// # Errors
///
/// A missing, orphaned, duplicated, or misplaced row is [`ProjectionError::CorruptRow`].
pub fn verify_rows(conn: &impl QueryRow) -> Result<(), ProjectionError> {
    let (live, rows, distinct): (i64, i64, i64) = conn.query_row(
        "SELECT (SELECT count(*) FROM occurrences o
                 WHERE NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)),
                (SELECT count(*) FROM lexical),
                (SELECT count(DISTINCT occurrence_id) FROM lexical)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if live != rows || rows != distinct {
        return Err(ProjectionError::CorruptRow);
    }
    // Outer joins retain orphaned rows for refusal rather than hiding them from the scan.
    let mut statement = conn.prepare(
        "SELECT l.rowid, l.occurrence_id, l.original, l.parts,
                CASE WHEN length(p.bytes)<=?1 AND t.occurrence_id IS NULL THEN p.bytes END,
                o.project_digest
         FROM lexical l
         LEFT JOIN occurrences o ON o.occurrence_id=l.occurrence_id
         LEFT JOIN payloads p ON p.payload_id=o.payload_id
         LEFT JOIN occurrence_tombstones t ON t.occurrence_id=o.occurrence_id",
    )?;
    let max_payload_bytes =
        i64::try_from(kernel::MAX_PAYLOAD_BYTES).map_err(|_| ProjectionError::CorruptRow)?;
    let mut rows = statement.query([max_payload_bytes])?;
    while let Some(row) = rows.next()? {
        let stored: i64 = row.get(0)?;
        let occurrence_id: String = row.get(1)?;
        let project_digest: Option<String> = row.get(5)?;
        if !rowids(project_digest.as_deref(), &occurrence_id)
            .is_some_and(|words| words.contains(&stored))
        {
            return Err(ProjectionError::CorruptRow);
        }
        let payload = row
            .get::<_, Option<Vec<u8>>>(4)?
            .ok_or(ProjectionError::CorruptRow)?;
        let text = std::str::from_utf8(&payload).map_err(|_| ProjectionError::CorruptRow)?;
        let bound = NonZeroUsize::new(payload.len()).unwrap_or(NonZeroUsize::MIN);
        if !same_text(
            &analyzed(text, bound)?,
            &row.get::<_, String>(2)?,
            &row.get::<_, String>(3)?,
        ) {
            return Err(ProjectionError::CorruptRow);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineIdentity {
    pub sqlite_version: String,
    pub sqlite_source_id: String,
}

/// A literal query against `lexical` confirms that FTS5 is linked and that the table's tokenizer loads; a build without either cannot prepare it.
///
/// # Errors
///
/// A missing FTS5 module or tokenizer is [`ProjectionError::Unsupported`]; any other engine error is [`ProjectionError::Sqlite`].
pub fn probe_engine(conn: &impl QueryRow) -> Result<EngineIdentity, ProjectionError> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM lexical WHERE lexical MATCH '\"probe\"')",
        [],
        |row| row.get::<_, bool>(0),
    )
    .map_err(|error| {
        let message = error.to_string();
        if message.contains("no such module") || message.contains("tokenizer") {
            ProjectionError::Unsupported {
                reason: "the linked SQLite has no FTS5 or cannot load the lexical tokenizer",
            }
        } else {
            ProjectionError::from(error)
        }
    })?;
    let (sqlite_version, sqlite_source_id): (String, String) =
        conn.query_row("SELECT sqlite_version(), sqlite_source_id()", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
    if sqlite_version.as_bytes() != rusqlite::ffi::SQLITE_VERSION.to_bytes()
        || sqlite_source_id.as_bytes() != rusqlite::ffi::SQLITE_SOURCE_ID.to_bytes()
    {
        return Err(ProjectionError::Unsupported {
            reason: "the linked SQLite differs from the bundled build in the analysis identity",
        });
    }
    Ok(EngineIdentity {
        sqlite_version,
        sqlite_source_id,
    })
}
