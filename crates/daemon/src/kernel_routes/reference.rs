//! A host's pointer to a record of its own, one row a key of the domain [`DOMAIN_ID`] for each principal.
//!
//! `docs/host-wire-protocol.md` states the two operations, their bounds and their answers in Section 7.22.
//!
//! An overwrite reaches a decision's payload alone, so the key and the fields stand there and in nothing else: each id is
//! made of a digest, the order is the row's source revision, and an answer, which a receipt keeps, names the host's
//! revision and no text. A commit that writes a stored revision overwrites the one ahead of it, so of a key's stored
//! revisions the newest alone can hold a text.

use std::collections::HashSet;

use kernel::{
    DecisionPayload, DecisionSpec, Envelope, KernelError, RemediationTarget, Sensitivity,
    SourceClass, StoredDecision, TaintClass, is_clean_identity,
};
use portable_contract::{
    KEY_BYTES, MAX_CANDIDATE_FIELDS, MAX_REFERENCE_FIELDS_TOTAL_BYTES, MAX_REVISION,
};
use serde::{Deserialize, Serialize};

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
    /// The host's own statement, held to its bounds and not compared.
    revision: i64,
    order: i64,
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
        pair_is_in_range(&self.key, self.revision) && is_in_range(self.order)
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
    /// A reference that the operation leaves as it is stands, and nothing was written.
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

/// Prototype of outside seat h716, not for landing: the floor of a reader's references, as a log keeps its low-water
/// mark. The host that lost its list hands in every record that the reader may read, at orders from a number `X` on, and
/// then hands in this key at the order `X`: that ends each reference of the principal that was handed in below `X`, and
/// from then on a `refer` below `X` that would take effect is answered as for a key that stands retired. The floor is the order of this key's own
/// row, so it is stored as every reference is, survives a restart as one does, and a `retire` of the key takes it back. The
/// prototype carries it through the gateway as it stands, as a `refer` with no field; a change for landing would name a
/// form of its own.
const FLOOR_KEY: &str = "eidnara.floor";

/// The most references that one commit of a floor ends; one that leaves more answers as a reference that stands, so
/// that the host sends the floor again.
const FLOOR_PART: i64 = 10_000;

/// The floor that stands for the route's principal.
fn floor(envelope: &Envelope<'_>, project: &ProjectBinding) -> Result<Option<i64>, KernelError> {
    let newest = Row::of(project, FLOOR_KEY).newest(envelope)?;
    Ok(newest
        .filter(|newest| newest.standing.is_some())
        .map(|newest| newest.order))
}

/// Ends the references of the route's principal that were handed in below `order`, [`FLOOR_PART`] of them at most.
/// Whether more stand below it.
fn end_below(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    order: i64,
    overwrote: &mut bool,
) -> Result<bool, KernelError> {
    let own = Row::of(project, FLOOR_KEY);
    let below =
        envelope.live_decision_ids_below(&project.reader_id(), DOMAIN_ID, order, FLOOR_PART + 2)?;
    let mut ended = 0;
    for id in below {
        let digest = (id.strip_prefix(OBJECT_PREFIX)).and_then(|rest| rest.rsplit_once('_'));
        let Some((digest, _)) = digest.filter(|(digest, _)| *digest != own.0) else {
            continue;
        };
        let row = Row(digest.to_owned());
        let newest = row.newest(envelope)?;
        let Some(newest) = newest.filter(|it| it.standing.is_some() && it.order < order) else {
            continue;
        };
        if ended == FLOOR_PART {
            return Ok(true);
        }
        row.end(envelope, &newest, overwrote)?;
        ended += 1;
    }
    Ok(false)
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
) -> Result<Answer, KernelError> {
    if refer.key == FLOOR_KEY && end_below(envelope, project, refer.order, overwrote)? {
        // The pair of this answer is not the one sent, which tells it from the answer of a floor that stands above.
        return Ok(Answer::Stands {
            revision: refer.revision + 1,
            order: refer.order,
        });
    }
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
    // A hand-in that would take effect below the floor is of an incarnation that is gone. No reference stands under its
    // key then, since the floor ended each one below it, and the answer is that of a key that stands retired.
    if refer.key != FLOOR_KEY
        && let Some(floor) = floor(envelope, project)?
        && refer.order < floor
    {
        return Ok(Answer::Retired { order: floor - 1 });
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
        // Prototype of outside seat h716, not for landing: where the fields that stood are the fields handed in, the
        // store's log holds no text of this key that the new row does not hold as well, so this hand-in owes no
        // truncation of the log.
        let same_text =
            (newest.standing.as_ref()).is_some_and(|(_, fields)| *fields == refer.fields);
        let mut unowed = false;
        let owed = if same_text { &mut unowed } else { overwrote };
        row.end(envelope, newest, owed)?;
    }
    envelope.insert_attributed_decision(spec, attribution)?;
    admit(envelope, &object_id, classes)?;
    Ok(handed_in)
}

/// Retires the reference of a key where the row's order is not above the operation's, at any revision, and keeps the row
/// with its own order.
pub(super) fn retire(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    retire: &Retire,
    overwrote: &mut bool,
) -> Result<Answer, KernelError> {
    let row = Row::of(project, &retire.key);
    let Some(newest) = row.newest(envelope)? else {
        return Ok(Answer::Missing);
    };
    let order = newest.order;
    if let Some((revision, _)) = newest.standing
        && order > retire.order
    {
        return Ok(Answer::Stands { revision, order });
    }
    row.end(envelope, &newest, overwrote)?;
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
