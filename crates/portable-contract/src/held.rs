//! What a client holds of the records its Reads answered, for the life of one binding.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::{
    Coverage, FindAnswer, FindBody, FindResult, Freshness, Label, MemoryContent, ReadAnswer,
    ReadBody, ReadOutcome, Reply,
};

/// The most bytes of text a client holds: each record's source, key, three text fields, source kind and lineage.
const MAX_HELD_BYTES: usize = 8 * 1024 * 1024;

/// What a source, a key and a revision name, as a Read of this binding answered it, beside a later Find's result
/// that names the same three. It is no `content` answer of a Read: it does not say that the pair is still current.
///
/// It stands for the binding's life alone, so a host keeps none of it past the next Bind or the gateway's end. It
/// carries no scope: a host shares it no further than the binding. Its `Debug` form holds the memory's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldContent {
    pub content: MemoryContent,
    pub source_kind: String,
    pub lineage: String,
    /// The label of the Find's result, not the one the Read answered.
    pub label: Option<Label>,
}

/// A source, and a key and a revision within it.
pub(crate) type Pair = (String, String, u64);

/// The records one binding's Reads answered, by their pairs, and the pairs the latest Find named.
#[derive(Default)]
pub(crate) struct Held {
    /// Each record with no label, which a Find's result gives.
    records: HashMap<Pair, HeldContent>,
    /// The pairs of `records` that the latest Find named in a source it reported current. A record that a Read
    /// gives behind that Find is not among them.
    named: HashSet<Pair>,
    /// The bytes of `records` under [`MAX_HELD_BYTES`].
    bytes: usize,
}

impl fmt::Debug for Held {
    /// Leaves out the records, which hold memory text.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Held")
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

impl Held {
    /// Keeps the record that `reply` answers for a Read of `pair`: a `content` answer at the pair's own revision,
    /// where the pair is not held yet and the record fits beside what is held.
    pub(crate) fn keep(&mut self, pair: Pair, reply: &Reply<ReadAnswer>) {
        let Reply::Answer(ReadAnswer {
            body:
                ReadBody::Answered(ReadOutcome::Content {
                    revision,
                    content,
                    provenance,
                }),
            ..
        }) = reply
        else {
            return;
        };
        let texts = [
            &pair.0,
            &pair.1,
            &content.category,
            &content.summary,
            &content.rationale,
            &provenance.source_kind,
            &provenance.lineage,
        ];
        let bytes = self.bytes + texts.iter().map(|text| text.len()).sum::<usize>();
        if *revision != pair.2 || bytes > MAX_HELD_BYTES || self.records.contains_key(&pair) {
            return;
        }
        self.bytes = bytes;
        let held = HeldContent {
            content: content.clone(),
            source_kind: provenance.source_kind.clone(),
            lineage: provenance.lineage.clone(),
            label: None,
        };
        self.records.insert(pair, held);
    }

    /// Takes `reply` as the latest Find's: no earlier Find's names stand behind it, and a reply that is no found
    /// answer names nothing.
    pub(crate) fn name(&mut self, reply: &Reply<FindAnswer>) {
        self.named.clear();
        let Reply::Answer(FindAnswer {
            body: FindBody::Found { results, sources },
            ..
        }) = reply
        else {
            return;
        };
        let current = |source: &str| {
            sources.iter().any(|report| {
                report.source == source
                    && matches!(
                        report.coverage,
                        Coverage::Complete { freshness } | Coverage::Partial { freshness, .. }
                            if freshness == Freshness::Current
                    )
            })
        };
        let named = (results.iter())
            .filter(|result| current(&result.source))
            .map(pair)
            .filter(|pair| self.records.contains_key(pair));
        self.named.extend(named);
    }

    /// The record held for `result` under its label, where the latest Find named its pair.
    pub(crate) fn beside(&self, result: &FindResult) -> Option<HeldContent> {
        let pair = pair(result);
        let held = self.named.get(&pair).and(self.records.get(&pair))?;
        Some(HeldContent {
            label: result.label,
            ..held.clone()
        })
    }
}

/// The pair a Find's result names.
fn pair(result: &FindResult) -> Pair {
    (result.source.clone(), result.key.clone(), result.revision)
}
