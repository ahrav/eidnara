//! The live occurrences of each class as a count and a sum of their identifiers. The writer moves both in the
//! transaction that inserts or tombstones an occurrence, and the source of a window's rows can state the same two
//! values for the window's end without sending a row again, so a window that leaves out a row or an invalidation is
//! refused where it is applied.
//!
//! An occurrence identifier is the lowercase SHA-256 hex of its tuple. The sum reads the 32 bytes as four
//! little-endian 64-bit words and adds them lane by lane, modulo 2^64; a removal subtracts them. Sums of equal sets are
//! equal whatever the order of the changes. The sum is a check against omission and repetition, not against an author
//! of identifiers: a writer that can choose identifiers can make two sets of one sum.

use kernel::source_identity::OccurrenceClass;
use rusqlite::params;
use storage::GuardedConn;

use crate::ProjectionError;

const CLASSES: usize = OccurrenceClass::ALL.len();

/// One class's live occurrences: how many, and the lane-wise sum of their identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassSet {
    pub live: u64,
    pub lanes: [u64; 4],
}

/// Every class's [`ClassSet`], in [`OccurrenceClass::ALL`] order. The same type carries a difference between two sets:
/// its counts and lanes wrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LiveSet {
    classes: [ClassSet; CLASSES],
}

/// A window's end at which the writer's live set is not the stated one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "the window ends with {kept} live {class} occurrences where its source states {stated}, or with other ones"
)]
pub struct LiveSetMismatch {
    pub class: &'static str,
    pub stated: u64,
    pub kept: u64,
}

fn index(class: OccurrenceClass) -> usize {
    OccurrenceClass::ALL
        .iter()
        .position(|candidate| *candidate == class)
        .expect("every class is listed")
}

/// The four words of an identifier, or `CorruptRow` for a text that is no SHA-256 in lowercase hex.
fn words(occurrence_id: &str) -> Result<[u64; 4], ProjectionError> {
    let (chunks, []) = occurrence_id.as_bytes().as_chunks::<16>() else {
        return Err(ProjectionError::CorruptRow);
    };
    if chunks.len() != 4 {
        return Err(ProjectionError::CorruptRow);
    }
    let nibble = |digit: u8| match digit {
        b'0'..=b'9' => Ok(digit - b'0'),
        b'a'..=b'f' => Ok(digit - b'a' + 10),
        _ => Err(ProjectionError::CorruptRow),
    };
    let mut lanes = [0u64; 4];
    for (lane, chunk) in lanes.iter_mut().zip(chunks) {
        let mut bytes = [0u8; 8];
        for (byte, [high, low]) in bytes.iter_mut().zip(chunk.as_chunks::<2>().0) {
            *byte = (nibble(*high)? << 4) | nibble(*low)?;
        }
        *lane = u64::from_le_bytes(bytes);
    }
    Ok(lanes)
}

impl LiveSet {
    pub fn class(&self, class: OccurrenceClass) -> ClassSet {
        self.classes[index(class)]
    }

    /// Counts `occurrence_id` live under `class`.
    ///
    /// # Errors
    ///
    /// `CorruptRow` for an identifier that is no SHA-256 in lowercase hex.
    pub fn insert(
        &mut self,
        class: OccurrenceClass,
        occurrence_id: &str,
    ) -> Result<(), ProjectionError> {
        let words = words(occurrence_id)?;
        let set = &mut self.classes[index(class)];
        set.live = set.live.wrapping_add(1);
        for (lane, word) in set.lanes.iter_mut().zip(words) {
            *lane = lane.wrapping_add(word);
        }
        Ok(())
    }

    /// Takes `occurrence_id` out of the live ones of `class`.
    ///
    /// # Errors
    ///
    /// `CorruptRow` for an identifier that is no SHA-256 in lowercase hex.
    pub fn remove(
        &mut self,
        class: OccurrenceClass,
        occurrence_id: &str,
    ) -> Result<(), ProjectionError> {
        let words = words(occurrence_id)?;
        let set = &mut self.classes[index(class)];
        set.live = set.live.wrapping_sub(1);
        for (lane, word) in set.lanes.iter_mut().zip(words) {
            *lane = lane.wrapping_sub(word);
        }
        Ok(())
    }

    /// The set of `occurrences`, each named once.
    ///
    /// # Errors
    ///
    /// `CorruptRow` for an identifier that is no SHA-256 in lowercase hex.
    pub fn of<'a>(
        occurrences: impl IntoIterator<Item = (OccurrenceClass, &'a str)>,
    ) -> Result<Self, ProjectionError> {
        let mut set = Self::default();
        for (class, occurrence_id) in occurrences {
            set.insert(class, occurrence_id)?;
        }
        Ok(set)
    }

    /// The first class, in [`OccurrenceClass::ALL`] order, whose count or sum differs from `stated`'s.
    pub fn first_difference(&self, stated: &Self) -> Option<LiveSetMismatch> {
        OccurrenceClass::ALL.into_iter().find_map(|class| {
            let (kept, stated) = (self.class(class), stated.class(class));
            (kept != stated).then_some(LiveSetMismatch {
                class: class.code(),
                stated: stated.live,
                kept: kept.live,
            })
        })
    }
}

fn to_bytes(lanes: [u64; 4]) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    for (chunk, lane) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(lanes) {
        *chunk = lane.to_le_bytes();
    }
    bytes
}

fn from_bytes(bytes: &[u8]) -> Result<[u64; 4], ProjectionError> {
    let (chunks, []) = bytes.as_chunks::<8>() else {
        return Err(ProjectionError::CorruptRow);
    };
    if chunks.len() != 4 {
        return Err(ProjectionError::CorruptRow);
    }
    let mut lanes = [0u64; 4];
    for (lane, chunk) in lanes.iter_mut().zip(chunks) {
        *lane = u64::from_le_bytes(*chunk);
    }
    Ok(lanes)
}

/// The set the writer keeps. A class with no row holds nothing live.
///
/// # Errors
///
/// `CorruptRow` for a row of no class, a negative count, or lanes of another length; SQLite errors as they come.
pub fn kept(conn: &GuardedConn<'_>) -> Result<LiveSet, ProjectionError> {
    let mut set = LiveSet::default();
    let mut statement = conn.prepare_cached("SELECT class,live,lanes FROM live_set")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let class: String = row.get(0)?;
        let class = OccurrenceClass::from_code(&class).ok_or(ProjectionError::CorruptRow)?;
        let live: i64 = row.get(1)?;
        let lanes: Vec<u8> = row.get(2)?;
        set.classes[index(class)] = ClassSet {
            live: u64::try_from(live).map_err(|_| ProjectionError::CorruptRow)?,
            lanes: from_bytes(&lanes)?,
        };
    }
    Ok(set)
}

/// Moves the kept set by `change` in the caller's transaction: one read, and one write for each class that `change`
/// touches. `change` is a difference, so its counts and lanes wrap.
///
/// # Errors
///
/// `CorruptRow` where a class would hold fewer than zero live occurrences; SQLite errors as they come.
pub(crate) fn move_by(conn: &GuardedConn<'_>, change: &LiveSet) -> Result<(), ProjectionError> {
    if *change == LiveSet::default() {
        return Ok(());
    }
    #[cfg(feature = "test-support")]
    if UNKEPT.with(std::cell::Cell::get) {
        return Ok(());
    }
    let kept = kept(conn)?;
    let mut write = conn.prepare_cached(
        "INSERT INTO live_set(class,live,lanes) VALUES (?1,?2,?3)
         ON CONFLICT(class) DO UPDATE SET live=excluded.live,lanes=excluded.lanes",
    )?;
    for class in OccurrenceClass::ALL {
        let by = change.class(class);
        if by == ClassSet::default() {
            continue;
        }
        let mut after = kept.class(class);
        after.live = after.live.wrapping_add(by.live);
        for (lane, word) in after.lanes.iter_mut().zip(by.lanes) {
            *lane = lane.wrapping_add(word);
        }
        let live = i64::try_from(after.live).map_err(|_| ProjectionError::CorruptRow)?;
        write.execute(params![
            class.code(),
            live,
            to_bytes(after.lanes).as_slice()
        ])?;
    }
    Ok(())
}

/// The live set read from the rows: every occurrence without a tombstone. A scan of both tables, which the kept set
/// stands in for; an audit can hold the two against each other.
///
/// # Errors
///
/// `CorruptRow` for a row of no class or an identifier that is no SHA-256; SQLite errors as they come.
pub fn scanned(conn: &GuardedConn<'_>) -> Result<LiveSet, ProjectionError> {
    let mut set = LiveSet::default();
    let mut statement = conn.prepare_cached(
        "SELECT o.class,o.occurrence_id FROM occurrences o
         WHERE NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let class = row
            .get_ref(0)?
            .as_str()
            .map_err(|_| ProjectionError::CorruptRow)?;
        let class = OccurrenceClass::from_code(class).ok_or(ProjectionError::CorruptRow)?;
        let occurrence_id = row
            .get_ref(1)?
            .as_str()
            .map_err(|_| ProjectionError::CorruptRow)?;
        set.insert(class, occurrence_id)?;
    }
    Ok(set)
}

#[cfg(feature = "test-support")]
thread_local! {
    static UNKEPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Leaves the set unkept on this thread while `unkept` holds, so one binary times the writer with it and without.
#[cfg(feature = "test-support")]
pub fn leave_unkept_for_test(unkept: bool) {
    UNKEPT.with(|flag| flag.set(unkept));
}
