//! A host's pointer to a record that the host owns: one row a key in the domain `host-references`, under the scope of
//! the route's project and principal. The host's own count of its hand-ins, the order, decides between two of them.
//!
//! `docs/host-wire-protocol.md` states the two operations and their answers in Section 7.22.

use std::collections::HashSet;

use kernel::source_identity::identity_digest;
use kernel::{
    DecisionPayload, DecisionSpec, Envelope, KernelError, ObjectRow, RemediationTarget,
    Sensitivity, SourceClass, TaintClass, is_clean_identity,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::commit::{CommitFailure, admit, decision_scope, ensure_writer_domain};
use super::project::ProjectBinding;
use crate::window_coverage::MAX_SAFE_INTEGER;

/// The domain of the references. The daemon alone writes and changes its rows, as those of
/// [`crate::block_order::DOMAIN_ID`].
pub(crate) const DOMAIN_ID: &str = "host-references";
/// The prefixes of a reference's object id and decision id.
const ID_PREFIXES: [&str; 2] = ["hrp_", "hrd_"];
/// The prefix of the ids that the domain's own row takes where another row holds `domain:host-references`
/// ([`ensure_writer_domain`]).
const DOMAIN_ROW_PREFIX: &str = "hrr_";
/// The source kind of a reference, which no caller's row can carry.
pub(crate) const SOURCE_KIND: &str = "host_reference";
const DECISION_KIND: &str = "host_reference";
/// Who overwrote a text, as the change event of the overwrite names it.
const OVERWRITTEN_BY: &str = "eidnara-daemon/host-references";

const MAX_KEY_BYTES: usize = 512;
const MAX_FIELDS: usize = 16;
/// The most bytes of one reference's fields together.
const MAX_FIELDS_BYTES: usize = 512;

/// Whether `id` is an id that this module derives.
pub(crate) fn is_reserved_id(id: &str) -> bool {
    id.starts_with(DOMAIN_ROW_PREFIX) || ID_PREFIXES.iter().any(|prefix| id.starts_with(prefix))
}

/// Whether `object` is a reference that this module wrote. A row of the domain with another source kind is one that a
/// caller of an earlier build wrote there, of which claims can have been published as of any other domain's.
pub(crate) fn is_reference(object: &ObjectRow) -> bool {
    object.domain_id == DOMAIN_ID && object.source_kind == SOURCE_KIND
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

fn is_count(value: i64) -> bool {
    (0..=MAX_SAFE_INTEGER).contains(&value)
}

impl Refer {
    /// Whether each member is within its bound and the store would keep the key and the fields as they are. A masked key
    /// would name another record than the host's.
    pub(super) fn is_acceptable(&self) -> bool {
        let is_clean = || {
            let DecisionPayload { summary, rationale } = self.payload();
            [&self.key, &summary, &rationale]
                .into_iter()
                .all(|text| is_clean_identity(text))
        };
        (1..=MAX_KEY_BYTES).contains(&self.key.len())
            && is_count(self.revision)
            && is_count(self.order)
            && self.fields.len() <= MAX_FIELDS
            && self.fields.iter().map(String::len).sum::<usize>() <= MAX_FIELDS_BYTES
            && is_clean()
    }

    /// The one place of the key and the fields, since an overwrite reaches no other. The summary is what a
    /// matching page tests; the rationale has no member names, which a query's words could meet and by which the scan
    /// would take a key for a secret.
    fn payload(&self) -> DecisionPayload {
        DecisionPayload {
            summary: self.fields.join("\n"),
            rationale: json!([self.key, self.revision, self.fields]).to_string(),
        }
    }
}

impl Retire {
    pub(super) fn is_acceptable(&self) -> bool {
        (1..=MAX_KEY_BYTES).contains(&self.key.len()) && is_count(self.revision)
    }
}

/// The most references that one `retire_references` names, which is the batch of `erase_project`.
const MAX_RETIRED: usize = 256;

/// The outside seat h349's prototype: the references that a principal's access end takes, named together, or with no
/// `entries` every reference of the route's principal, 256 a commit, which a host repeats until it takes fewer.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RetireSet {
    #[serde(default)]
    entries: Option<Vec<Retire>>,
}

impl RetireSet {
    pub(super) fn is_acceptable(&self) -> bool {
        self.entries.as_ref().is_none_or(|entries| {
            (1..=MAX_RETIRED).contains(&entries.len()) && entries.iter().all(Retire::is_acceptable)
        })
    }
}

/// What an operation answers. A receipt keeps it, so it holds nothing of the key and of the fields.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub(crate) enum Answer {
    /// The reference stands as it was handed in.
    Written { revision: i64, order: i64 },
    /// Another hand-in stands.
    Changed { revision: i64, order: i64 },
    /// The key stands retired.
    Retired { order: i64 },
    /// The key was never handed in.
    Missing,
    /// So many of the references that a `retire_references` named stood at their revision and were ended.
    RetiredSet { retired: usize },
}

/// The ids of a key's rows, all made of one digest of the project, the principal and the key.
struct Ids(String);

impl Ids {
    fn of(project: &ProjectBinding, key: &str) -> Self {
        let named = json!([project.reader_key(), key]).to_string();
        Self(identity_digest(named.as_bytes()))
    }

    /// The object id and the decision id of the key's row `number`.
    fn row(&self, number: u64) -> [String; 2] {
        ID_PREFIXES.map(|prefix| format!("{prefix}{}_{number}", self.0))
    }

    /// The key's newest row. The rows are numbered from 0 without a gap, since each write takes the number behind the
    /// newest and the store deletes none. So a key of many hand-ins costs a search and no walk.
    ///
    /// Another writer's row under the id, which a caller of an earlier build could write, is no reference: the operation is
    /// refused as the kernel refuses a row under a held id, and the row stays as it is and is not told of.
    fn newest(&self, envelope: &Envelope<'_>) -> Result<Option<Row>, KernelError> {
        let stands = |number| {
            let [object_id, _] = self.row(number);
            Ok(envelope.supersession_row(&object_id)?.is_some())
        };
        if !stands(0)? {
            return Ok(None);
        }
        let (mut number, mut step) = (0, 1);
        // The step doubles past each row that it finds and halves at each miss, down to none.
        while step > 0 {
            if stands(number + step)? {
                number += step;
                step *= 2;
            } else {
                step /= 2;
            }
        }
        let [object_id, _] = self.row(number);
        let object = (envelope.object_state(&object_id)?)
            .map(|state| state.object)
            .filter(|object| {
                let is_own = object.object_kind == "decision" && object.source_id == self.0;
                is_own && is_reference(object)
            })
            .ok_or(KernelError::Conflict)?;
        Ok(Some(Row {
            number,
            object_id,
            order: object.source_revision,
            is_live: object.invalidated_commit_seq.is_none(),
        }))
    }
}

struct Row {
    number: u64,
    object_id: String,
    order: i64,
    is_live: bool,
}

impl Row {
    /// The revision and the fields of the reference that stands in the row, which is live.
    fn standing(&self, envelope: &Envelope<'_>) -> Result<(i64, Vec<String>), KernelError> {
        let ids = std::slice::from_ref(&self.object_id);
        let row = envelope.decisions_for_objects(ids)?.pop();
        let kept = row.and_then(|row| serde_json::from_str(&row.payload.rationale).ok());
        let (_, revision, fields): (String, _, _) = kept.ok_or(KernelError::CorruptCanonicalRow)?;
        Ok((revision, fields))
    }

    /// Overwrites the one text that the key's rows hold: each write overwrote the row ahead of its own.
    fn overwrite(&self, envelope: &mut Envelope<'_>) -> Result<(), KernelError> {
        let target = RemediationTarget::DecisionPayload {
            object_id: self.object_id.clone(),
        };
        envelope.remediate_text(target, OVERWRITTEN_BY, crate::now_ms())
    }
}

/// The error that rolls the commit back behind an answer that writes nothing, which `refused` takes.
fn unchanged(refused: &mut Option<CommitFailure>, answer: Answer) -> KernelError {
    *refused = Some(CommitFailure::Unchanged(answer));
    KernelError::Conflict
}

/// Keeps the reference where its order is above the one that the key's newest row has, live or not, and overwrites that
/// row. Answers beside the answer whether it overwrote one.
pub(super) fn refer(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    refer: &Refer,
    refused: &mut Option<CommitFailure>,
) -> Result<(Answer, bool), KernelError> {
    let ids = Ids::of(project, &refer.key);
    let (revision, order) = (refer.revision, refer.order);
    let newest = ids.newest(envelope)?;
    if let Some(kept) = newest.as_ref().filter(|kept| order <= kept.order) {
        if !kept.is_live {
            return Err(unchanged(refused, Answer::Retired { order: kept.order }));
        }
        let (kept_revision, fields) = kept.standing(envelope)?;
        let is_same = (order, revision, &refer.fields) == (kept.order, kept_revision, &fields);
        let answer = if is_same {
            Answer::Written { revision, order }
        } else {
            Answer::Changed {
                revision: kept_revision,
                order: kept.order,
            }
        };
        return Err(unchanged(refused, answer));
    }
    let next = newest.as_ref().map_or(0, |kept| kept.number + 1);
    let replaced = newest.filter(|kept| kept.is_live);
    ensure_writer_domain(envelope, DOMAIN_ID, DOMAIN_ROW_PREFIX)?;
    // The scope says whose the row is, so the row names nobody.
    let (scope_id, _) = decision_scope(
        envelope,
        project,
        true,
        &mut [false; 2],
        &mut HashSet::new(),
        refused,
    )?;
    let [object_id, decision_id] = ids.row(next);
    let spec = DecisionSpec {
        decision_id,
        object_id: object_id.clone(),
        domain_id: DOMAIN_ID.into(),
        proposition_id: None,
        scope_id: Some(scope_id),
        anchor_id: None,
        evidence_id: None,
        decision_kind: DECISION_KIND.into(),
        payload: refer.payload(),
        source_kind: SOURCE_KIND.into(),
        source_id: ids.0,
        source_revision: order,
        sensitivity: Sensitivity::Normal,
    };
    if let Some(replaced) = &replaced {
        replaced.overwrite(envelope)?;
        envelope.supersede_decision(&replaced.object_id, spec)?;
    } else {
        envelope.insert_decision(spec)?;
    }
    let classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
    admit(envelope, &object_id, classes)?;
    Ok((Answer::Written { revision, order }, replaced.is_some()))
}

/// Overwrites and ends the reference where the named revision stands. The order stays in the row, so a hand-in that is
/// late for it changes nothing.
pub(super) fn retire(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    retire: &Retire,
    refused: &mut Option<CommitFailure>,
) -> Result<Answer, KernelError> {
    let Some(kept) = Ids::of(project, &retire.key).newest(envelope)? else {
        return Err(unchanged(refused, Answer::Missing));
    };
    let order = kept.order;
    if !kept.is_live {
        return Err(unchanged(refused, Answer::Retired { order }));
    }
    let (revision, _) = kept.standing(envelope)?;
    if revision != retire.revision {
        return Err(unchanged(refused, Answer::Changed { revision, order }));
    }
    kept.overwrite(envelope)?;
    envelope.retire_decision(&kept.object_id)?;
    Ok(Answer::Retired { order })
}

/// Overwrites and ends each named reference whose revision stands, all in one commit, and passes over each other one,
/// as a `retire_reference` that changes nothing does. Where none stands the commit is rolled back.
pub(super) fn retire_set(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    set: &RetireSet,
    refused: &mut Option<CommitFailure>,
) -> Result<Answer, KernelError> {
    let mut retired = 0;
    let Some(entries) = &set.entries else {
        // The scope of the rows that the route's principal alone reads is the one point at which they all hang: the
        // host names no key, so it needs no list of what it handed in.
        let scope_id = project.reader_id();
        for object_id in envelope.live_decisions_under_scope(DOMAIN_ID, &scope_id, MAX_RETIRED)? {
            let state = envelope.object_state(&object_id)?;
            if !state.is_some_and(|state| is_reference(&state.object)) {
                continue;
            }
            let target = RemediationTarget::DecisionPayload {
                object_id: object_id.clone(),
            };
            envelope.remediate_text(target, OVERWRITTEN_BY, crate::now_ms())?;
            envelope.retire_decision(&object_id)?;
            retired += 1;
        }
        if retired == 0 {
            return Err(unchanged(refused, Answer::RetiredSet { retired }));
        }
        return Ok(Answer::RetiredSet { retired });
    };
    for retire in entries {
        let kept = Ids::of(project, &retire.key).newest(envelope)?;
        let Some(kept) = kept.filter(|kept| kept.is_live) else {
            continue;
        };
        if kept.standing(envelope)?.0 != retire.revision {
            continue;
        }
        kept.overwrite(envelope)?;
        envelope.retire_decision(&kept.object_id)?;
        retired += 1;
    }
    if retired == 0 {
        return Err(unchanged(refused, Answer::RetiredSet { retired }));
    }
    Ok(Answer::RetiredSet { retired })
}
