//! A prototype of the outside seats h224 and h291, which the contract's document does not define: the gateway's own
//! index of the references that hosts handed in to records of their own, one file for a workspace under a directory of
//! the data root. The index is the seat h224's, less its Read. The home is the third that the seat weighed, "an index
//! of a host's records": it needs no change of the daemon
//! and none of the internal wire, and the daemon's store, its delete and its erase know nothing of it.
//!
//! The file holds, for each reference, the principal that handed it in, the host's key, the host's revision and the
//! permitted metadata, and for each `write` that took effect its `write_id`, its principal, its form's word and its
//! pair. It holds no content of a record, no length and no digest of anything. A `refer` or a `retire` rewrites the file
//! whole under a lock of the workspace's own, through a new file that takes its place, so a reader sees one state.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use portable_contract::{Refusal, WriteBody, WriteForm, WriteOutcome, WriteRequest};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// One reference as the index holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Held {
    /// The principal that handed it in, which alone finds it.
    principal: String,
    pub(crate) key: String,
    pub(crate) revision: u64,
    /// The permitted metadata: a Find matches it, and no answer returns it.
    pub(crate) fields: Vec<String>,
    /// When it was handed in last, in milliseconds of the Unix epoch by the gateway's clock: the start of its lease,
    /// where the gateway's launch sets one. An index that an earlier commit of the prototype wrote reads as 0.
    #[serde(default)]
    handed_ms: u64,
}

/// The gateway's clock in milliseconds of the Unix epoch.
fn now_ms() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

/// A `write` that took effect, kept to answer the same `write` sent again. It holds none of the metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Effect {
    principal: String,
    write_id: String,
    /// Whether the write was a `retire`; else it was a `refer`.
    retired: bool,
    key: String,
    revision: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Index {
    references: Vec<Held>,
    effects: Vec<Effect>,
    /// The references that were retired under the order by revision, for [`TOMBSTONE_MS`] behind the retirement.
    #[serde(default)]
    tombstones: Vec<Tombstone>,
}

/// What is left of a retired reference where the host's revision orders the writes: no key, a digest of it, so that a
/// `refer` of the retired pair that arrives late does not bring the reference back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Tombstone {
    principal: String,
    /// The SHA-256 of the host's key, in hexadecimal digits.
    key_digest: String,
    /// The revision that was retired.
    revision: u64,
    retired_ms: u64,
}

/// How long a tombstone stands: a day, behind which a late `refer` of a retired pair is a first write.
const TOMBSTONE_MS: u64 = 24 * 60 * 60 * 1_000;

/// A `refer` or a `retire` where the gateway's launch asks that the host's revision order the writes of a key and no
/// receipt be kept: a prototype of the outside seat h291, after a conditional write. A `refer` below the revision that
/// the principal's reference holds changes nothing and answers `changed` with that revision; one at or above it
/// replaces the reference. A `retire` of the held pair removes it and leaves a tombstone, under which a `refer` at or
/// below the retired revision answers `missing`; a `retire` of a key that is not held answers `missing`, so a `retire`
/// sent again does. A `write_id` orders nothing here and is kept nowhere.
fn ordered(
    stored: &mut Index,
    principal: &str,
    key: &str,
    revision: u64,
    fields: Option<&Vec<String>>,
) -> WriteOutcome {
    let now = now_ms();
    (stored.tombstones).retain(|buried| now.saturating_sub(buried.retired_ms) <= TOMBSTONE_MS);
    let key_digest = format!("{:x}", Sha256::digest(key.as_bytes()));
    let place =
        (stored.references.iter()).position(|held| held.principal == principal && held.key == key);
    let buried = (stored.tombstones.iter())
        .position(|buried| buried.principal == principal && buried.key_digest == key_digest);
    let held_at = place.map(|place| stored.references[place].revision);
    let (key, principal) = (key.to_owned(), principal.to_owned());
    match (fields, held_at) {
        (Some(_), Some(held)) if held > revision => WriteOutcome::Changed {
            key,
            revision: held,
        },
        (Some(_), None) if buried.is_some_and(|at| stored.tombstones[at].revision >= revision) => {
            WriteOutcome::Missing
        }
        (Some(fields), _) => {
            let reference = Held {
                principal,
                key: key.clone(),
                revision,
                fields: fields.clone(),
                handed_ms: now,
            };
            match place {
                Some(place) => stored.references[place] = reference,
                None => stored.references.push(reference),
            }
            if let Some(at) = buried {
                stored.tombstones.remove(at);
            }
            WriteOutcome::Written { key, revision }
        }
        (None, None) => WriteOutcome::Missing,
        (None, Some(held)) if held != revision => WriteOutcome::Changed {
            key,
            revision: held,
        },
        (None, Some(_)) => {
            stored.references.remove(place.unwrap_or_default());
            stored.tombstones.push(Tombstone {
                principal,
                key_digest,
                revision,
                retired_ms: now,
            });
            WriteOutcome::Written { key, revision }
        }
    }
}

/// The index file of the workspace whose root is `root`, under `directory`: its name is the SHA-256 of the root's
/// bytes, which names the workspace and nothing a host handed in.
pub(crate) fn index_of(directory: &Path, root: &Path) -> PathBuf {
    let name = Sha256::digest(root.as_os_str().as_encoded_bytes());
    directory.join(format!("{name:x}.json"))
}

/// The index as the file holds it; a file that does not stand is an index of nothing.
fn load(index: &Path) -> std::io::Result<Index> {
    match std::fs::read(index) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(std::io::Error::other),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Index::default()),
        Err(error) => Err(error),
    }
}

/// Puts `stored` in the index's place through a new file beside it, synced ahead of the exchange.
fn store(index: &Path, stored: &Index) -> std::io::Result<()> {
    let staged = index.with_extension("staged");
    let mut file = (OpenOptions::new().write(true).create(true).truncate(true))
        .mode(0o600)
        .open(&staged)?;
    file.write_all(&serde_json::to_vec(stored).map_err(std::io::Error::other)?)?;
    file.sync_all()?;
    std::fs::rename(&staged, index)?;
    let directory = index
        .parent()
        .ok_or_else(|| std::io::Error::other("no directory"))?;
    File::open(directory)?.sync_all()
}

/// The references of the workspace that the principal handed in, or `None` where the index does not read. With a
/// `lease`, a reference that was handed in longer ago than the lease is passed over: the host hands a reference in
/// again for as long as its record stands and the principal may read it, and one that it does not renew is found no
/// longer, though nobody told the provider why.
pub(crate) fn held(index: &Path, principal: &str, lease: Option<Duration>) -> Option<Vec<Held>> {
    let references = load(index).ok()?.references.into_iter();
    let now = now_ms();
    let within = |held: &Held| {
        lease
            .is_none_or(|lease| u128::from(now.saturating_sub(held.handed_ms)) <= lease.as_millis())
    };
    Some(
        references
            .filter(|held| held.principal == principal && within(held))
            .collect(),
    )
}

/// What a `write` on the references does and answers for the principal: a `refer` hands a reference in, or replaces the
/// one of its key, and a `retire` of the stored pair takes it back. A write sent again under its `write_id` takes no
/// further effect, and another write under that `write_id` is refused. Where the index does not read or write, the
/// answer is `unavailable`.
pub(crate) fn write(
    index: &Path,
    principal: &str,
    request: &WriteRequest,
    by_revision: bool,
) -> WriteBody {
    let (key, revision, fields) = match &request.form {
        WriteForm::Refer(refer) => (&refer.key, refer.revision, Some(&refer.fields)),
        WriteForm::Retire(retire) => (&retire.key, retire.revision, None),
        WriteForm::Put(_) | WriteForm::Correct(_) => {
            return WriteBody::Answered(WriteOutcome::Denied);
        }
    };
    let written = |key: &str, revision| {
        let key = key.to_owned();
        WriteBody::Answered(WriteOutcome::Written { key, revision })
    };
    let applied = || -> std::io::Result<WriteBody> {
        let directory = index
            .parent()
            .ok_or_else(|| std::io::Error::other("no directory"))?;
        (std::fs::DirBuilder::new().recursive(true).mode(0o700)).create(directory)?;
        // One writer at a time for a workspace. The lock ends with the file's handle, at the function's end.
        let lock = (OpenOptions::new().write(true).create(true).truncate(false))
            .mode(0o600)
            .open(index.with_extension("lock"))?;
        lock.lock()?;
        let mut stored = load(index)?;
        if by_revision {
            let outcome = ordered(&mut stored, principal, key, revision, fields);
            if matches!(outcome, WriteOutcome::Written { .. }) {
                store(index, &stored)?;
            }
            return Ok(WriteBody::Answered(outcome));
        }
        let sent_before = (stored.effects.iter())
            .find(|effect| effect.principal == principal && effect.write_id == request.write_id);
        if let Some(effect) = sent_before {
            let pair = (effect.retired, &effect.key, effect.revision);
            return Ok(if pair == (fields.is_none(), key, revision) {
                written(key, revision)
            } else {
                let refusal = Refusal::WriteIdReused;
                WriteBody::Refused { refusal }
            });
        }
        let place = (stored.references.iter())
            .position(|held| held.principal == principal && held.key == *key);
        match (fields, place) {
            // The host names the current revision of its record, so a reference to that record is replaced.
            (Some(fields), place) => {
                let reference = Held {
                    principal: principal.to_owned(),
                    key: key.clone(),
                    revision,
                    fields: fields.clone(),
                    handed_ms: now_ms(),
                };
                match place {
                    Some(place) => stored.references[place] = reference,
                    None => stored.references.push(reference),
                }
            }
            (None, None) => return Ok(WriteBody::Answered(WriteOutcome::Missing)),
            (None, Some(place)) if stored.references[place].revision != revision => {
                let revision = stored.references[place].revision;
                let key = key.clone();
                return Ok(WriteBody::Answered(WriteOutcome::Changed { key, revision }));
            }
            (None, Some(place)) => {
                stored.references.remove(place);
            }
        }
        stored.effects.push(Effect {
            principal: principal.to_owned(),
            write_id: request.write_id.clone(),
            retired: fields.is_none(),
            key: key.clone(),
            revision,
        });
        store(index, &stored)?;
        Ok(written(key, revision))
    };
    applied().unwrap_or(WriteBody::Answered(WriteOutcome::Unavailable))
}

/// Removes the index of the workspace whose root is `root`, with the lock and a staged file beside it: every reference
/// and every receipt of the workspace. An index that does not stand is removed already.
pub(crate) fn forget(directory: &Path, root: &Path) -> std::io::Result<()> {
    let index = index_of(directory, root);
    let beside = [index.with_extension("staged"), index.with_extension("lock")];
    for file in std::iter::once(index).chain(beside) {
        match std::fs::remove_file(file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    match File::open(directory) {
        Ok(directory) => directory.sync_all(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
