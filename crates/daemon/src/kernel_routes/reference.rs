//! A host's pointer to a record of its own, one row a key of the domain [`DOMAIN_ID`] for each principal.
//!
//! `docs/host-wire-protocol.md` states the three operations, their bounds and their answers in Section 7.22.
//!
//! An overwrite reaches a decision's payload alone, so the key and the fields stand there and in nothing else: each id is
//! made of a digest, the order is the row's source revision, and an answer, which a receipt keeps, names the host's
//! revision and no text. A commit that writes a stored revision overwrites the one ahead of it, so of a key's stored
//! revisions the newest alone can hold a text.
//!
//! A pass is receipts alone, each of them this module's own beside that of the commit: of its begin, of its taken close with
//! the count, of its end, and a mark for each key that a `refer` names in it. Its close leaves a row that is younger than the
//! begin, or whose key a receipt behind it marks.

use std::collections::HashSet;

use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, Envelope, KernelError, MARK_DIGITS,
    RemediationTarget, Sensitivity, SourceClass, StoredDecision, TaintClass, is_clean_identity,
};
use portable_contract::{
    KEY_BYTES, MAX_CANDIDATE_FIELDS, MAX_REFERENCE_FIELDS_TOTAL_BYTES, MAX_REVISION, PASS_BYTES,
};
use serde::{Deserialize, Deserializer, Serialize};

use super::commit::{CommitFailure, admit, decision_scope, ensure_writer_domain};
use super::project::ProjectBinding;

pub(super) const DOMAIN_ID: &str = "host-references";
/// The prefixes of a reference's object id and decision id, and of an id of the domain's own row.
const OBJECT_PREFIX: &str = "hrp_";
const DECISION_PREFIX: &str = "hrd_";
const DOMAIN_ROW_PREFIX: &str = "hrr_";
/// The source kind and the decision kind of a reference, and who its change events say overwrote one.
const REFERENCE: &str = "host_reference";
/// The most references that one close retires.
const PASS_BATCH: usize = 256;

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
    #[serde(default, deserialize_with = "present")]
    pass: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Retire {
    key: String,
    /// The host's own statement, held to its bounds and not compared.
    revision: i64,
    order: i64,
}

/// The begin of a pass or, with the count of the keys that it named, its close.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pass {
    name: String,
    #[serde(default, deserialize_with = "present")]
    count: Option<i64>,
}

/// Reads a member that may be left out, and takes no `null` for that.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(from: D) -> Result<Option<T>, D::Error> {
    T::deserialize(from).map(Some)
}

impl Pass {
    /// Whether each member is in its bounds.
    pub(super) fn is_taken(&self) -> bool {
        is_a_pass(&self.name) && self.count.is_none_or(is_in_range)
    }
}

fn is_a_pass(name: &str) -> bool {
    (PASS_BYTES.0..=PASS_BYTES.1).contains(&name.len())
}

/// The digits that a pass of the route's principal has in the key of a receipt, or with no name those of the principal. The
/// word between the two parts keeps a pass apart from a key of the same name, whose row is named by the two alone.
fn group_of(project: &ProjectBinding, pass: Option<&str>) -> String {
    let reader = project.reader_key();
    let mut digits = match pass {
        Some(name) => crate::block_order::digest(&[&reader, "pass", name]),
        None => crate::block_order::digest(&[&reader]),
    };
    digits.truncate(MARK_DIGITS);
    digits
}

/// The intent of a receipt of a pass, which is no commit's own.
fn receipt_of(operation_key: String) -> CommitIntent {
    CommitIntent {
        producer: REFERENCE.to_owned(),
        request_digest: crate::block_order::digest(&[&operation_key]),
        operation_key,
        actor: REFERENCE.to_owned(),
        cause: REFERENCE.to_owned(),
    }
}

/// Marks the row of a key that a `refer` was answered for, in the group of its pass or of none. Where the principal had no
/// pass ever begun there is nothing to keep it from, and the send leaves nothing more.
fn mark(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    row: &Row,
    pass: Option<&str>,
) -> Result<(), KernelError> {
    let ever = receipt_of(format!("{}:ever", group_of(project, None)));
    if envelope.stored_receipt(ever)?.is_some() {
        let (lineage, group) = (&row.0[..MARK_DIGITS], group_of(project, pass));
        let at = envelope.commit_seq();
        envelope.record_receipt(receipt_of(format!("{lineage}:{group}:{at}")), "")?;
    }
    Ok(())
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
            && self.pass.as_deref().is_none_or(is_a_pass)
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
    /// The key has no row to retire, or no pass of the name was begun.
    Missing,
    /// The pass stands begun.
    Begun,
    /// The close is taken, and this commit retired so many references. `more` says whether another was left.
    Passed { retired: usize, more: bool },
    /// The pass named another number of keys than its close says, or had when its close was taken.
    Miscounted { named: i64 },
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
            let payload = payload(envelope, &self.id(OBJECT_PREFIX, number))?;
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
}

fn payload(envelope: &Envelope<'_>, object_id: &str) -> Result<Vec<u8>, KernelError> {
    Ok(envelope.decision_content(object_id)?.stored_payload)
}

/// Overwrites the payload of a stored revision by the function that an erase uses, sets `overwrote` where it held a text, and
/// retires it where it is live. One that is not live is overwritten too: a build that knows no reference can have retired it
/// with its text.
fn end(
    envelope: &mut Envelope<'_>,
    object_id: &str,
    is_live: bool,
    overwrote: &mut bool,
) -> Result<(), KernelError> {
    let held = payload(envelope, object_id)?;
    let target = RemediationTarget::DecisionPayload {
        object_id: object_id.to_owned(),
    };
    envelope.remediate_text(target, REFERENCE, crate::now_ms())?;
    *overwrote |= payload(envelope, object_id)? != held;
    if is_live {
        envelope.retire_decision(object_id)?;
    }
    Ok(())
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
    let row = Row::of(project, &refer.key);
    let newest = row.newest(envelope)?;
    let is_repeat = (newest.as_ref()).is_some_and(|it| {
        let same = |(revision, fields)| (revision, fields) == (&refer.revision, &refer.fields);
        it.order == refer.order && it.standing.as_ref().is_some_and(|(it, of)| same((it, of)))
    });
    // A repeat writes no row behind a begin, and a close has to leave what the host was told stands.
    if refer.pass.is_some() || is_repeat {
        mark(envelope, project, &row, refer.pass.as_deref())?;
    }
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
            Some(_) if is_repeat => handed_in,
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
        let object_id = row.id(OBJECT_PREFIX, newest.number);
        end(envelope, &object_id, newest.standing.is_some(), overwrote)?;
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
    let is_live = newest.standing.is_some();
    if let Some((revision, _)) = newest.standing
        && order > retire.order
    {
        return Ok(Answer::Stands { revision, order });
    }
    let object_id = row.id(OBJECT_PREFIX, newest.number);
    end(envelope, &object_id, is_live, overwrote)?;
    Ok(Answer::Done {
        revision: None,
        order,
    })
}

/// Begins a pass, or takes its close and retires up to [`PASS_BATCH`] of the references of the route's principal that stand
/// from ahead of the begin and that nothing marks since. The first close with the pass's own count is taken, and the count is
/// kept: behind it a close that says another is miscounted still, and each other operation on the pass goes on with it,
/// whatever a later `refer` names.
pub(super) fn pass(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    pass: &Pass,
    overwrote: &mut bool,
) -> Result<Answer, KernelError> {
    let group = group_of(project, Some(&pass.name));
    let receipt = |what: &str| receipt_of(format!("{group}:{what}"));
    let Some(begin) = envelope.stored_receipt(receipt("begun"))? else {
        if pass.count.is_some() {
            return Ok(Answer::Missing);
        }
        let ever = receipt_of(format!("{}:ever", group_of(project, None)));
        if envelope.stored_receipt(ever.clone())?.is_none() {
            envelope.record_receipt(ever, "")?;
        }
        envelope.record_receipt(receipt("begun"), "")?;
        return Ok(Answer::Begun);
    };
    let since = begin.commit_seq;
    let taken = envelope.stored_receipt(receipt("taken"))?;
    let named = match (&taken, pass.count) {
        (Some(taken), _) => (taken.result.parse()).map_err(|_| KernelError::CorruptCanonicalRow)?,
        (None, None) => return Ok(Answer::Begun),
        (None, Some(_)) => envelope.lineages_marked_since(REFERENCE, &group, since)?,
    };
    if pass.count.is_some_and(|count| count != named) {
        return Ok(Answer::Miscounted { named });
    }
    if taken.is_none() {
        envelope.record_receipt(receipt("taken"), &named.to_string())?;
    } else if envelope.stored_receipt(receipt("ended"))?.is_some() {
        let (retired, more) = (0, false);
        return Ok(Answer::Passed { retired, more });
    }
    let of = [&project.reader_id(), DOMAIN_ID, REFERENCE];
    let mut left = envelope.unmarked_decisions_since(REFERENCE, of, since, PASS_BATCH + 1)?;
    let more = left.len() > PASS_BATCH;
    left.truncate(PASS_BATCH);
    for object_id in &left {
        end(envelope, object_id, true, overwrote)?;
    }
    if !more {
        envelope.record_receipt(receipt("ended"), "")?;
    }
    let retired = left.len();
    Ok(Answer::Passed { retired, more })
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
