//! What was made from a memory: the live records that hold a run of its words. They are looked for in the commit that corrects
//! or erases the memory, since behind an erase no row tells its words.
//!
//! `docs/host-wire-protocol.md` states what follows for them in Sections 7.12 and 7.16.

use std::collections::BTreeSet;
use std::time::Instant;

use kernel::{Disposition, Envelope, EventKind, KernelError, KernelStore, StoredDecision};
use memory_store::erased_words::ErasedWords;
use serde_json::{Value, json};

use super::commit::record;
use super::erase::first_id;
use super::project::{ProjectBinding, ScopeFilter};
use crate::memory_capture::unattributed;

/// The reason on the stale mark of a record that quotes one that changed.
const REASON: &str = "quotes a corrected record";

/// A live record that holds words of another.
pub(super) struct Quote {
    pub(super) object_id: String,
    /// The first id of its chain.
    pub(super) key: String,
    scope_id: String,
    author: Option<String>,
}

/// The texts of memories that others are looked through for.
#[derive(Default)]
pub(super) struct Said {
    says: Vec<String>,
    /// Why they hold. Many records give one reason in the same words, so another quotes it by what it says alone.
    why: Vec<String>,
}

impl Said {
    /// Adds what the decision says, as another can quote it: its summary behind the label of a quotation, or each field of a
    /// rejected approach. The words of the labels stand in every such record, a date in those of one day, and a short reason,
    /// as "it is too slow", in many. Answers its rationale.
    fn says(&mut self, envelope: &Envelope<'_>, object_id: &str) -> Result<String, KernelError> {
        let content = envelope.decision_content(object_id)?;
        let stored =
            StoredDecision::decode(&content.stored_payload).map_err(|_| KernelError::Fault)?;
        let said = unattributed(&stored.summary);
        if content.decision_kind == "REJECTED_APPROACH" {
            let fields = said.lines().filter_map(|line| line.split_once(": "));
            let fields = fields.filter(|(label, said)| match *label {
                "Rejection reason" => said.split_whitespace().count() >= 8,
                label => label != "Expires at",
            });
            self.says.extend(fields.map(|(_, said)| said.to_owned()));
        } else {
            self.says.push(said.to_owned());
        }
        Ok(stored.rationale.into_owned())
    }

    /// Adds the whole of the decision, as an erase takes it: of a captured memory also the sentence that the user typed.
    pub(super) fn add(
        &mut self,
        envelope: &Envelope<'_>,
        object_id: &str,
    ) -> Result<(), KernelError> {
        let rationale = self.says(envelope, object_id)?;
        if portable_gateway::said(&rationale).is_none() {
            self.why.push(rationale);
        } else if let Ok(record) = serde_json::from_str::<Value>(&rationale) {
            self.says
                .extend(record["quote"].as_str().map(str::to_owned));
        }
        Ok(())
    }

    pub(super) fn is_empty(&self) -> bool {
        self.says.is_empty()
    }

    /// What is looked for of them, less what one of `but` says.
    pub(super) fn words(&self, but: &Said) -> Result<Words, KernelError> {
        let words = |texts: &[String]| {
            let words = ErasedWords::new(&json!(texts).to_string());
            Ok(words.map_err(|_| KernelError::Fault)?.quoted(&but.says))
        };
        let (says, why) = (words(&self.says)?, words(&self.why)?);
        Ok(Words { says, why })
    }
}

pub(super) struct Words {
    says: ErasedWords,
    why: ErasedWords,
}

impl Words {
    fn are_in(&self, stored: &StoredDecision<'_>) -> bool {
        // The rationale of a captured memory is JSON, whose strings are looked through one by one.
        let behind = || self.says.cut_json(&stored.rationale);
        let [says, why] = [&self.says, &self.why].map(|words| words.cut(&stored.summary));
        says.or(why).or_else(behind).is_some()
    }
}

/// What a read ahead of the store's writer found: the live records that hold words of the texts it was given, as of a commit.
/// The commit that changes those texts looks at these again and at each record written since, and so not at every record of
/// the workspace while it holds the writer. The default names none as of no commit.
#[derive(Default)]
pub(crate) struct Ahead {
    tip: i64,
    ids: Vec<String>,
}

/// The look ahead of a commit that corrects the records `corrected`. One that fails leaves the whole look to the commit, and
/// so does one for no record.
pub(crate) fn ahead<'a>(
    store: &KernelStore,
    project: &ProjectBinding,
    deadline: Instant,
    corrected: impl Iterator<Item = &'a str>,
) -> Ahead {
    let corrected: Vec<_> = corrected.collect();
    if corrected.is_empty() {
        return Ahead::default();
    }
    let looked = store.preview(deadline, |preview| {
        let mut said = Said::default();
        for id in &corrected {
            said.says(preview, id)?;
        }
        let words = said.words(&Said::default())?;
        let mut ids = Vec::new();
        preview.live_decisions(project.scope(), "memory", (0, &[]), |id, _, payload| {
            if StoredDecision::decode(payload).is_ok_and(|stored| words.are_in(&stored)) {
                ids.push(id.to_owned());
            }
            Ok(())
        })?;
        Ok(ids)
    });
    looked.map_or_else(|_| Ahead::default(), |(tip, ids)| Ahead { tip, ids })
}

/// The live records of the route's memory that hold one of the `words`, but for those of the `keys`.
pub(super) fn look(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    keys: &BTreeSet<String>,
    words: &Words,
    ahead: &Ahead,
) -> Result<Vec<Quote>, KernelError> {
    let (project, mut found) = (filter.project().clone(), Vec::new());
    let since = (ahead.tip, &*ahead.ids);
    envelope.live_decisions(&project, "memory", since, |object_id, scope_id, payload| {
        // A row that does not decode is served to nobody, and is no reason to refuse the correction of another.
        let Ok(stored) = StoredDecision::decode(payload) else {
            return Ok(());
        };
        if !words.are_in(&stored) || !filter.matches_in(envelope, Some(scope_id))? {
            return Ok(());
        }
        let key = key_of(envelope, filter, object_id)?;
        if let Some(key) = key.filter(|key| !keys.contains(key)) {
            found.push(Quote {
                object_id: object_id.to_owned(),
                key,
                scope_id: scope_id.to_owned(),
                author: stored.author,
            });
        }
        Ok(())
    })?;
    Ok(found)
}

/// The first id of the chain that `object_id` stands in.
fn key_of(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<Option<String>, KernelError> {
    let state = envelope.object_state(object_id)?;
    let object = state.ok_or(KernelError::NotFound)?.object;
    let head = (object.object_id, object.created_commit_seq);
    first_id(envelope, filter, head)
}

/// Marks as stale what quotes the records that this commit `corrected`, each named by its last revision and by the record that
/// says what holds instead: a live record that holds words of the old text which that one does not say.
///
/// A record that was approved as the user's own statement is hers to change, one that carries a mark keeps it, and one of
/// those `repeated` by the message that corrects says what still holds. Where the corrected record is one that a single
/// person reads, a shared record that she did not write is passed over, since its mark would tell others of the correction.
pub(crate) fn outdate(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    corrected: &[(String, String)],
    repeated: &[&String],
    ahead: &Ahead,
) -> Result<(), KernelError> {
    if corrected.is_empty() {
        return Ok(());
    }
    let filter = &mut ScopeFilter::new(project);
    let (mut keys, mut old, mut new) = (BTreeSet::new(), Said::default(), Said::default());
    let (shared, mut is_private) = (project.scope_id(), false);
    for (object_id, successor) in corrected {
        let state = envelope.object_state(object_id)?;
        is_private |= state.ok_or(KernelError::NotFound)?.scope_id.as_ref() != Some(&shared);
        keys.extend(key_of(envelope, filter, object_id)?);
        old.says(envelope, object_id)?;
        new.says(envelope, successor)?;
    }
    let words = old.words(&new)?;
    for row in look(envelope, filter, &keys, &words, ahead)? {
        let is_hers = row.author.as_deref() == project.principal();
        let is_told = is_private && !is_hers && row.scope_id == shared;
        if is_told || repeated.contains(&&row.object_id) {
            continue;
        }
        let prior = match envelope.subject_admission(&row.object_id) {
            Ok(Some((prior, None))) if prior.disposition == Disposition::Active => prior,
            // No event of this policy can follow one of an earlier policy.
            Ok(_) | Err(KernelError::AdmissionPolicy) => continue,
            Err(error) => return Err(error),
        };
        let classes = (prior.source_class, prior.taint_class);
        let (id, mark) = (&row.object_id, EventKind::MarkStale);
        record(envelope, id, classes, mark, None, REASON)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::kernel_route_fixtures::{
        ensure_domain, ensure_route_scope, intent, memory_decision_spec,
    };

    const OLD: &str = "Nightly backups of the ledger volume are copied to the ulmofrax bucket.";

    /// A quote that another writer commits between the look ahead and the commit of the correction is marked, and so is one
    /// that the look ahead found. The correction reads the texts of these two alone: a third record, whose text says the words
    /// though the look ahead is told that it did not, stays as it was. Rejects a correction that goes by the look ahead
    /// alone, and one that reads every record of the workspace while it holds the writer.
    #[test]
    fn a_quote_that_lands_behind_the_look_ahead_is_marked() {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let writes = |id: &str, text: &str| {
            let written = store.commit(intent(id), |envelope| {
                ensure_domain(envelope, "memory")?;
                let scope = ensure_route_scope(envelope, dir.path())?.1;
                let spec = memory_decision_spec(id, &scope, "DECISION", text);
                envelope.insert_decision(spec)?;
                super::super::commit::admit(
                    envelope,
                    id,
                    super::super::commit::derive_classes("assistant").unwrap(),
                )?;
                Ok(String::new())
            });
            written.unwrap();
        };
        writes("rule", OLD);
        writes("ahead", &format!("Noted: {OLD}"));
        writes("unread", &format!("Kept: {OLD}"));
        let soon = Instant::now() + Duration::from_secs(20);
        let mut looked = ahead(&store, &project, soon, ["rule"].into_iter());
        assert_eq!(looked.ids.len(), 3, "{:?}", looked.ids);
        looked.ids.retain(|id| id != "unread");
        writes("behind", &format!("Copied: {OLD}"));

        let corrected = store.commit(intent("correct"), |envelope| {
            let scope = ensure_route_scope(envelope, dir.path())?.1;
            let mut next = memory_decision_spec("rule-2", &scope, "DECISION", "No backups.");
            next.source_id = "rule-lineage".to_owned();
            next.source_revision = 2;
            envelope.supersede_decision("rule", next)?;
            let ended = [("rule".to_owned(), "rule-2".to_owned())];
            outdate(envelope, &project, &ended, &[], &looked)?;
            Ok(String::new())
        });
        corrected.unwrap();
        let read = store.preview(soon, |preview| {
            let stands = |id| Ok(preview.subject_admission(id)?.unwrap().0.disposition);
            ["ahead", "behind", "unread"]
                .into_iter()
                .map(stands)
                .collect::<Result<Vec<_>, _>>()
        });
        let expected = [Disposition::Stale, Disposition::Stale, Disposition::Active];
        assert_eq!(read.unwrap().1, expected);
    }
}
