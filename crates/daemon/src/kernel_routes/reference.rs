//! A host's pointer to a record of its own, one row a key of the domain [`DOMAIN_ID`] for each principal.
//!
//! `docs/host-wire-protocol.md` states the two operations, their bounds and their answers in Section 7.22.
//!
//! An overwrite reaches a decision's payload alone, so the key and the fields stand there and in nothing else: each id is
//! made of a digest, the order is the row's source revision, and an answer, which a receipt keeps, names the host's
//! revision and no text. A commit that writes a stored revision overwrites the one ahead of it, so of a key's stored
//! revisions the newest alone can hold a text.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use kernel::{
    CommitReadIncarnation, DecisionPayload, DecisionSpec, Envelope, KernelError, KernelStore,
    Preview, RemediationTarget, Sensitivity, SourceClass, StoredDecision, TaintClass,
    is_clean_identity,
};
use portable_contract::{
    KEY_BYTES, MAX_CANDIDATE_FIELDS, MAX_REFERENCE_FIELDS_TOTAL_BYTES, MAX_REVISION,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::commit::{CommitFailure, admit, decision_scope, ensure_writer_domain};
use super::project::ProjectBinding;

pub(super) const DOMAIN_ID: &str = "host-references";
/// The prefixes of a reference's object id and decision id, and of an id of the domain's own row.
const OBJECT_PREFIX: &str = "hrp_";
const DECISION_PREFIX: &str = "hrd_";
const DOMAIN_ROW_PREFIX: &str = "hrr_";
/// The source kind and the decision kind of a reference, and who its change events say overwrote one.
const REFERENCE: &str = "host_reference";

/// Whether `id` is an id that this module derives.
pub(super) fn is_reserved_id(id: &str) -> bool {
    [OBJECT_PREFIX, DECISION_PREFIX, DOMAIN_ROW_PREFIX]
        .iter()
        .any(|prefix| id.starts_with(prefix))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Refer {
    key: String,
    revision: i64,
    order: i64,
    fields: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Retire {
    key: String,
    revision: i64,
}

fn pair_is_in_range(key: &str, revision: i64) -> bool {
    (KEY_BYTES.0..=KEY_BYTES.1).contains(&key.len()) && is_in_range(revision)
}

fn is_in_range(number: i64) -> bool {
    u64::try_from(number).is_ok_and(|number| number <= MAX_REVISION)
}

impl Refer {
    /// Whether each member is in its bounds and the store keeps the key and the fields as they are.
    pub(super) fn is_taken(&self) -> bool {
        const _: () = assert!(KEY_BYTES.1 == 512 && MAX_REVISION == (1 << 53) - 1);
        const _: () =
            assert!(MAX_CANDIDATE_FIELDS == 16 && MAX_REFERENCE_FIELDS_TOTAL_BYTES == 512);
        pair_is_in_range(&self.key, self.revision)
            && is_in_range(self.order)
            && self.fields.len() <= MAX_CANDIDATE_FIELDS
            && self.fields.iter().map(String::len).sum::<usize>() <= MAX_REFERENCE_FIELDS_TOTAL_BYTES
            // The escapes of the stored form can hide what the scan finds in a field, and that form can join two fields.
            && (self.fields.iter().chain([&self.key, &self.rationale()])).all(|text| is_clean_identity(text))
    }

    /// The stored rationale: a JSON array of the revision and the array of the fields. No member has a name, since a
    /// matching page would find the name in every row.
    fn rationale(&self) -> String {
        serde_json::to_string(&(self.revision, &self.fields)).expect("numbers and strings encode")
    }
}

impl Retire {
    /// Whether each member is in its bounds. The key is not scanned: an earlier build can have kept one that this
    /// build's scan finds a secret in, and it has to go.
    pub(super) fn is_taken(&self) -> bool {
        pair_is_in_range(&self.key, self.revision)
    }
}

/// What stands under the key behind an operation. The commit's receipt keeps it, so it never names the key.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub(super) enum Answer {
    /// What the operation asks for stands, by this commit or by an earlier one; behind a `retire` no revision does.
    Done {
        #[serde(skip_serializing_if = "Option::is_none")]
        revision: Option<i64>,
        order: i64,
    },
    /// Another reference stands, and nothing was written.
    Stands { revision: i64, order: i64 },
    /// The key stands retired at an order that the `refer` does not pass, and nothing was written.
    Retired { order: i64 },
    /// The key has no row to retire.
    Missing,
}

/// The newest stored revision of a row.
struct Newest {
    number: u64,
    order: i64,
    /// The host's revision and the fields, while the reference stands.
    standing: Option<(i64, Vec<String>)>,
}

/// Outside seat h529's prototype. The level of one reader's copy: the exclusive or of [`Level::term`] over its standing
/// references, and how many stand. It names no revision and no order: a new revision alone asks for no new hand-in, and
/// the order is the host's own count. Two copies of one level hold the same keys with the same fields, but for a chance
/// of one in 2^256 where nobody chooses the texts to that end.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Level {
    digest: [u8; 32],
    count: u64,
}

impl Level {
    /// SHA-256 over the key and then each field in its order, each behind its length in bytes as a little-endian u64.
    fn term(key: &str, fields: &[String]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        for part in std::iter::once(key).chain(fields.iter().map(String::as_str)) {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part.as_bytes());
        }
        hasher.finalize().into()
    }

    fn turn(&mut self, term: [u8; 32]) {
        for (held, byte) in self.digest.iter_mut().zip(term) {
            *held ^= byte;
        }
    }

    /// The digest in lower-case hexadecimal, which is what a host states.
    pub(super) fn hex(&self) -> String {
        self.digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    pub(super) fn count(&self) -> u64 {
        self.count
    }
}

/// What the operations of one commit do to the level of the reader they write for.
#[derive(Default)]
pub(super) struct Moved {
    /// The store's history that the commit writes in, read under the writer's guard.
    history: Option<CommitReadIncarnation>,
    /// The reader's scope id; `None` until a reference changes.
    reader: Option<String>,
    turned: [u8; 32],
    stand_more: i64,
}

impl Moved {
    /// Nothing moved yet, in the history `history`.
    pub(super) fn within(history: CommitReadIncarnation) -> Self {
        Self {
            history: Some(history),
            ..Self::default()
        }
    }

    /// `took` stands no longer and `put` stands now, each the fields under `key`.
    fn change(
        &mut self,
        project: &ProjectBinding,
        key: &str,
        took: Option<&[String]>,
        put: Option<&[String]>,
    ) {
        self.reader.get_or_insert_with(|| project.reader_id());
        for (fields, more) in [(took, -1), (put, 1)] {
            if let Some(fields) = fields {
                let term = Level::term(key, fields);
                for (held, byte) in self.turned.iter_mut().zip(term) {
                    *held ^= byte;
                }
                self.stand_more += more;
            }
        }
    }

    /// Moves the level that the process keeps for the reader, where it keeps one, behind a commit that stands. Behind one
    /// whose end is not known the level is dropped, and the next ask reads the rows.
    pub(super) fn settle(self, levels: &mut Levels, stands: bool) {
        let (Some(history), Some(reader)) = (self.history, self.reader) else {
            return;
        };
        let place = (history, reader);
        if !stands {
            levels.remove(&place);
        } else if let Some(level) = levels.get_mut(&place) {
            level.turn(self.turned);
            level.count = level.count.saturating_add_signed(self.stand_more);
        }
    }
}

/// The levels that this process was asked for in one store, by the store's history and the reader's scope id. Each is a
/// copy of the rows and is kept nowhere else: the first ask reads the reader's rows, a commit of a reference moves the
/// level it finds, and a new process or a restored store has none.
pub(super) type Levels = HashMap<(CommitReadIncarnation, String), Level>;

/// The levels of each store that this process holds open, by the store's place in memory. A store that takes the place of
/// one that ended has another history, so it finds no level of the earlier one.
static SHELVES: LazyLock<Mutex<HashMap<usize, Arc<Mutex<Levels>>>>> = LazyLock::new(Mutex::default);

/// The levels of `store`, for [`held`] to take.
pub(super) fn levels_of(store: &KernelStore) -> Arc<Mutex<Levels>> {
    let place = std::ptr::from_ref(store) as usize;
    let mut shelves = SHELVES.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(shelves.entry(place).or_default())
}

/// A store's levels, held by one caller at a time. A commit that holds an operation on a reference takes them ahead of
/// the store's writer and gives them back behind [`Moved::settle`], and an ask takes them ahead of its reader, so no
/// level is read between a commit and its move.
pub(super) fn held(levels: &Mutex<Levels>) -> MutexGuard<'_, Levels> {
    levels.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Drops every level of the project whose digest is `project`, behind a deletion of its rows.
pub(super) fn forget_project(levels: &mut Levels, project: &str) {
    let scope = format!("{}{project}", super::project::SCOPE_ID_PREFIX);
    levels.retain(|(_, reader), _| !reader.starts_with(&scope));
}

/// The level of the copy that the route's reader holds, at the preview's state: the kept one, or one read from every
/// standing row of the reader and kept from here on.
pub(super) fn level_at(
    levels: &mut Levels,
    preview: &Preview<'_>,
    project: &ProjectBinding,
) -> Result<Level, KernelError> {
    let place = (preview.incarnation(), project.reader_id());
    if let Some(level) = levels.get(&place) {
        return Ok(*level);
    }
    let (mut level, mut is_whole) = (Level::default(), true);
    preview.live_decision_payloads(&place.1, DOMAIN_ID, |payload| {
        let stored = StoredDecision::decode(payload).ok();
        let standing = stored.and_then(|stored| {
            let told = serde_json::from_str::<(i64, Vec<String>)>(&stored.rationale).ok()?;
            Some((stored.summary.into_owned(), told.1))
        });
        match standing {
            Some((key, fields)) => {
                level.turn(Level::term(&key, &fields));
                level.count += 1;
            }
            None => is_whole = false,
        }
    })?;
    if !is_whole {
        return Err(KernelError::CorruptCanonicalRow);
    }
    levels.insert(place, level);
    Ok(level)
}

/// The row of a key for the route's principal, by the digest that its ids are made of. Its stored revisions are numbered
/// from 1 with no gap.
struct Row(String);

impl Row {
    fn of(project: &ProjectBinding, key: &str) -> Self {
        Self(crate::block_order::digest(&[&project.reader_key(), key]))
    }

    fn id(&self, prefix: &str, number: u64) -> String {
        format!("{prefix}{}_{number}", self.0)
    }

    /// The newest stored revision, found by a search of the object ids in steps that double and then halve.
    fn newest(&self, envelope: &Envelope<'_>) -> Result<Option<Newest>, KernelError> {
        let registered = |number| envelope.supersession_row(&self.id(OBJECT_PREFIX, number));
        let (mut number, mut newest, mut step) = (0, None, 1);
        while let Some(entry) = registered(number + step)? {
            (number, newest, step) = (number + step, Some(entry), step * 2);
        }
        while step > 1 {
            step /= 2;
            if let Some(entry) = registered(number + step)? {
                (number, newest) = (number + step, Some(entry));
            }
        }
        let Some(entry) = newest else { return Ok(None) };
        // A caller could store a row under the id before its prefix was reserved: a decision or an observation, whose source
        // kind is one of a closed few, or an artifact, which names any source kind and has no scope.
        let held = envelope.object_state(&self.id(OBJECT_PREFIX, number))?;
        if held.is_none_or(|held| held.scope_id.is_none() || held.object.source_kind != REFERENCE) {
            return Err(KernelError::Conflict);
        }
        let standing = if entry.invalidated_commit_seq.is_none() {
            let payload = self.payload(envelope, number)?;
            let standing = StoredDecision::decode(&payload)
                .and_then(|stored| serde_json::from_str(&stored.rationale));
            Some(standing.map_err(|_| KernelError::CorruptCanonicalRow)?)
        } else {
            None
        };
        Ok(Some(Newest {
            number,
            order: entry.source_revision,
            standing,
        }))
    }

    fn payload(&self, envelope: &Envelope<'_>, number: u64) -> Result<Vec<u8>, KernelError> {
        let content = envelope.decision_content(&self.id(OBJECT_PREFIX, number))?;
        Ok(content.stored_payload)
    }

    /// Overwrites the payload of the newest stored revision by the function that an erase uses, sets `overwrote` where it
    /// held a text, and retires it where it is live. One that is not live is overwritten too: a build that knows no
    /// reference can have retired it with its text.
    fn end(
        &self,
        envelope: &mut Envelope<'_>,
        newest: &Newest,
        overwrote: &mut bool,
    ) -> Result<(), KernelError> {
        let held = self.payload(envelope, newest.number)?;
        let object_id = self.id(OBJECT_PREFIX, newest.number);
        let target = RemediationTarget::DecisionPayload {
            object_id: object_id.clone(),
        };
        envelope.remediate_text(target, REFERENCE, crate::now_ms())?;
        *overwrote |= self.payload(envelope, newest.number)? != held;
        if newest.standing.is_some() {
            envelope.retire_decision(&object_id)?;
        }
        Ok(())
    }
}

/// Hands a reference in: above the row's order, or for a key with no row, it writes the next stored revision and
/// overwrites the one ahead of it. The row is read in the transaction that writes, so of two at once the later is judged
/// behind the earlier.
pub(super) fn refer(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    classes: (SourceClass, TaintClass),
    refer: &Refer,
    refused: &mut Option<CommitFailure>,
    overwrote: &mut bool,
    moved: &mut Moved,
) -> Result<Answer, KernelError> {
    let row = Row::of(project, &refer.key);
    let newest = row.newest(envelope)?;
    let handed_in = Answer::Done {
        revision: Some(refer.revision),
        order: refer.order,
    };
    if let Some(Newest {
        order, standing, ..
    }) = &newest
        && refer.order <= *order
    {
        let order = *order;
        return Ok(match standing {
            None => Answer::Retired { order },
            Some((revision, fields))
                if (refer.order, refer.revision, &refer.fields) == (order, *revision, fields) =>
            {
                handed_in
            }
            Some((revision, _)) => Answer::Stands {
                revision: *revision,
                order,
            },
        });
    }
    ensure_writer_domain(envelope, DOMAIN_ID, DOMAIN_ROW_PREFIX)?;
    let (mut ready, mut domains) = ([false; 2], HashSet::new());
    let (scope_id, attribution) =
        decision_scope(envelope, project, true, &mut ready, &mut domains, refused)?;
    let number = newest.as_ref().map_or(1, |newest| newest.number + 1);
    let object_id = row.id(OBJECT_PREFIX, number);
    let spec = DecisionSpec {
        decision_id: row.id(DECISION_PREFIX, number),
        object_id: object_id.clone(),
        domain_id: DOMAIN_ID.to_owned(),
        proposition_id: None,
        scope_id: Some(scope_id),
        anchor_id: None,
        evidence_id: None,
        decision_kind: REFERENCE.to_owned(),
        payload: DecisionPayload {
            summary: refer.key.clone(),
            rationale: refer.rationale(),
        },
        source_kind: REFERENCE.to_owned(),
        source_id: row.0.clone(),
        source_revision: refer.order,
        sensitivity: Sensitivity::Normal,
    };
    // The row that stood ends and has no successor: the Kernel refuses one behind a mark that another build recorded.
    if let Some(newest) = &newest {
        row.end(envelope, newest, overwrote)?;
    }
    envelope.insert_attributed_decision(spec, attribution)?;
    admit(envelope, &object_id, classes)?;
    let stood = newest.as_ref().and_then(|newest| newest.standing.as_ref());
    let took = stood.map(|(_, fields)| &fields[..]);
    moved.change(project, &refer.key, took, Some(&refer.fields));
    Ok(handed_in)
}

/// Retires the reference of a pair and keeps its row with the order.
pub(super) fn retire(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    retire: &Retire,
    overwrote: &mut bool,
    moved: &mut Moved,
) -> Result<Answer, KernelError> {
    let row = Row::of(project, &retire.key);
    let Some(newest) = row.newest(envelope)? else {
        return Ok(Answer::Missing);
    };
    let order = newest.order;
    if let Some((revision, _)) = newest.standing
        && revision != retire.revision
    {
        return Ok(Answer::Stands { revision, order });
    }
    row.end(envelope, &newest, overwrote)?;
    if let Some((_, fields)) = &newest.standing {
        moved.change(project, &retire.key, Some(fields), None);
    }
    Ok(Answer::Done {
        revision: None,
        order,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stores hold these ids, so they never change. The digest is `sha256sum` over the two parts, each behind its length
    /// as a little-endian u64: `<sha256 of "/workspace/project">:principal:<Section 7.2's digest of "alice">`, and "k".
    #[test]
    fn the_ids_of_a_reference_are_these() {
        let project = ProjectBinding::new(std::path::Path::new("/workspace/project"));
        let row = Row::of(&project.read_by(Some("alice")), "k");
        assert_eq!(
            row.id(OBJECT_PREFIX, 1),
            "hrp_fc4a518cc1ab0c9bebeb35fc9d35ecbd74fce0886dae6f32cbe8b45ad4acbe69_1"
        );
        assert_eq!(
            row.id(DECISION_PREFIX, 12),
            "hrd_fc4a518cc1ab0c9bebeb35fc9d35ecbd74fce0886dae6f32cbe8b45ad4acbe69_12"
        );
    }
}
