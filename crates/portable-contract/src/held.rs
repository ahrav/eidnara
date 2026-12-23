//! What a client holds of the records it has read, so that it reads a Find's results back with a Read for those
//! alone that it does not hold. A prototype of an outside seat, outside the contract's rules for a client: nothing
//! here is sent, and a provider cannot tell a client that holds records from one that reads every result.
//!
//! A Find's result names a record's current key and its revision in the state the Find searched, and a revision
//! covers the record's content and lineage (the contract document's sections on Find's answer and on keys and
//! revisions). A client that holds what a Read answered for a source, a key and a revision therefore holds what a
//! Read of a later result of the same three answers in that Find's state, and [`Held::read_back`] answers it with no
//! Read. The pair is read as a web cache reads an entity tag: equal pairs name equal content.
//!
//! Three things the pair does not cover, and what this module does about each:
//!
//! - The label is the caution the provider read when it made an answer, and it changes with no new revision. A held
//!   record is answered with the label of the Find's result, the latest word the client has.
//! - The source kind and the scope are members of a Read's provenance that the sentence on revisions does not
//!   name. Release 1's build stores one source kind for one revision of a key and answers the scope `workspace`
//!   alone; a provider that changes either under an equal pair is outside what this module assumes.
//! - Whether the record is still served. A held record is answered only for a result of a Find, which vouches that
//!   the record was visible to the binding in the state it searched; a key the caller kept from earlier is read
//!   with Read, which answers `changed` or `missing`.
//! - Whether the Find searched the records themselves. A source that reports `stale`, or a freshness word this
//!   crate does not know, answered from derived state that is behind its records, and the contract's table of words
//!   has the caller confirm such a result with Read. A result of a source whose report does not say `current` is
//!   read, held or not.
//!
//! A [`Held`] is of one binding. A key names a record within one provider's store, so what one gateway's Reads
//! answered is held for that gateway's binding and for no other.

use std::collections::HashMap;

use crate::{
    Coverage, FindResult, Freshness, MemoryContent, Provenance, ReadOutcome, SourceReport,
};

/// The source, the key and the revision of a result: the pair of key and revision, within its source.
type Pair = (String, String, u64);

/// One held record: what a Read answered, and when [`Held`] last answered or kept it.
#[derive(Clone)]
struct Entry {
    content: MemoryContent,
    provenance: Provenance,
    bytes: usize,
    used: u64,
}

/// The records a client holds for one binding, by source, key and revision, within a bound on their bytes. It holds
/// memory text, so it has no `Debug`.
pub struct Held {
    entries: HashMap<Pair, Entry>,
    bytes: usize,
    most_bytes: usize,
    /// The count of answers and keeps so far, which orders the entries by their last use.
    uses: u64,
}

impl Held {
    /// A client's records within `most_bytes`: the bytes of each record's key, its three text fields, its source
    /// kind and its lineage, summed. A record that passes the bound alone is never held, and keeping a record drops
    /// the records used longest ago until the sum fits.
    #[must_use]
    pub fn new(most_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            bytes: 0,
            most_bytes,
            uses: 0,
        }
    }

    /// How many records are held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no record is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// What a Read of each of `results` answers in the state of the Find that returned them, in their order: for a
    /// result whose source, key and revision are held and whose source `sources` reports `current`, the held
    /// `content` under the result's label, with no call; for every other result, what `read` answers, called once.
    /// A `content` answer at the result's revision is kept; any other answer is returned as it is and nothing is
    /// kept for it, so the caller acts on `changed`, `missing`, `denied` and `unavailable` as the contract's table
    /// of words gives.
    ///
    /// `results` and `sources` are those of one Find's answer, read back before the caller relies on a later state:
    /// a held record says what the record held when that Find searched, and no more.
    pub fn read_back(
        &mut self,
        results: &[FindResult],
        sources: &[SourceReport],
        mut read: impl FnMut(&FindResult) -> ReadOutcome,
    ) -> Vec<ReadOutcome> {
        results
            .iter()
            .map(|result| {
                let held = current(sources, &result.source)
                    .then(|| self.held(result))
                    .flatten();
                held.unwrap_or_else(|| {
                    let outcome = read(result);
                    self.keep(result, &outcome);
                    outcome
                })
            })
            .collect()
    }

    /// The held `content` answer for `result`, under the result's label, or `None` where its pair is not held.
    fn held(&mut self, result: &FindResult) -> Option<ReadOutcome> {
        self.uses += 1;
        let uses = self.uses;
        let entry = self.entries.get_mut(&pair(result))?;
        entry.used = uses;
        let mut provenance = entry.provenance.clone();
        provenance.label = result.label;
        Some(ReadOutcome::Content {
            revision: result.revision,
            content: entry.content.clone(),
            provenance,
        })
    }

    /// Keeps `outcome` for `result` where it is `content` at the result's revision and fits the bound alone.
    fn keep(&mut self, result: &FindResult, outcome: &ReadOutcome) {
        let ReadOutcome::Content {
            revision,
            content,
            provenance,
        } = outcome
        else {
            return;
        };
        let bytes = result.key.len()
            + content.category.len()
            + content.summary.len()
            + content.rationale.len()
            + provenance.source_kind.len()
            + provenance.lineage.len();
        if *revision != result.revision || bytes > self.most_bytes {
            return;
        }
        self.uses += 1;
        let entry = Entry {
            content: content.clone(),
            provenance: provenance.clone(),
            bytes,
            used: self.uses,
        };
        if let Some(replaced) = self.entries.insert(pair(result), entry) {
            self.bytes -= replaced.bytes;
        }
        self.bytes += bytes;
        while self.bytes > self.most_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(pair, _)| pair.clone())
            else {
                break;
            };
            if let Some(dropped) = self.entries.remove(&oldest) {
                self.bytes -= dropped.bytes;
            }
        }
    }
}

fn pair(result: &FindResult) -> Pair {
    (result.source.clone(), result.key.clone(), result.revision)
}

/// Whether `sources` reports `source` searched at a state that is not behind its records: `complete` or `partial`
/// with the freshness `current`. A source with no report, or with any other, is not.
fn current(sources: &[SourceReport], source: &str) -> bool {
    sources.iter().any(|report| {
        report.source == source
            && matches!(
                report.coverage,
                Coverage::Complete {
                    freshness: Freshness::Current
                } | Coverage::Partial {
                    freshness: Freshness::Current,
                    ..
                }
            )
    })
}
