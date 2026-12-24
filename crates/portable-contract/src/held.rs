//! What a client holds of the records its Reads answered, for the life of one binding.

use std::collections::HashMap;
use std::fmt;

use crate::{
    Coverage, FindAnswer, FindBody, FindResult, Freshness, Label, MemoryContent, ReadAnswer,
    ReadBody, ReadOutcome, ReadRequest, Reply,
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
type Pair = (String, String, u64);

/// What a Read answered for a pair. The answer's label is left out: each Find that names the pair gives its own.
struct Record {
    held: HeldContent,
    /// The number of the last Find that named the pair in a source it reported current.
    named_by: Option<u64>,
}

/// The records one binding's Reads answered, by their pairs.
#[derive(Default)]
pub(crate) struct Held {
    records: HashMap<Pair, Record>,
    /// How many Finds came since the holder was last emptied. A record stands beside the latest one's results alone.
    finds: u64,
    /// The bytes of `records` under [`MAX_HELD_BYTES`]; the bound itself once the provider has contradicted itself.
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
    /// Keeps the record that `reply` answers for `request`: a `content` answer at the revision asked for, where the
    /// record fits beside what is held. A pair that is held already keeps its record. Where the answer differs from
    /// it, the provider has broken the rule that a pair names one content, and nothing it answers is held any more.
    pub(crate) fn keep(&mut self, request: &ReadRequest, reply: &Reply<ReadAnswer>) {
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
        if *revision != request.revision {
            return;
        }
        let (source_kind, lineage) = (&provenance.source_kind, &provenance.lineage);
        let pair = (request.source.clone(), request.key.clone(), *revision);
        if let Some(Record { held, .. }) = self.records.get(&pair) {
            if (&held.content, &held.source_kind, &held.lineage) != (content, source_kind, lineage)
            {
                // Emptied and full: no record of this provider is kept before the next Bind.
                *self = Self {
                    bytes: MAX_HELD_BYTES,
                    ..Self::default()
                };
            }
            return;
        }
        let MemoryContent {
            category,
            summary,
            rationale,
        } = content;
        let texts = [
            &pair.0,
            &pair.1,
            category,
            summary,
            rationale,
            source_kind,
            lineage,
        ];
        let bytes = self.bytes + texts.iter().map(|text| text.len()).sum::<usize>();
        if bytes > MAX_HELD_BYTES {
            return;
        }
        self.bytes = bytes;
        let held = HeldContent {
            content: content.clone(),
            source_kind: source_kind.clone(),
            lineage: lineage.clone(),
            label: None,
        };
        self.records.insert(
            pair,
            Record {
                held,
                named_by: None,
            },
        );
    }

    /// Takes `reply` as the latest Find's: no earlier Find's names stand behind it, and a reply that is no found
    /// answer names nothing. A source is current where every report of it says so.
    pub(crate) fn name(&mut self, reply: &Reply<FindAnswer>) {
        self.finds += 1;
        let Reply::Answer(FindAnswer {
            body: FindBody::Found { results, sources },
            ..
        }) = reply
        else {
            return;
        };
        let mut current = HashMap::new();
        for report in sources {
            let says_so = matches!(
                report.coverage,
                Coverage::Complete { freshness } | Coverage::Partial { freshness, .. }
                    if freshness == Freshness::Current
            );
            *current.entry(&report.source).or_insert(true) &= says_so;
        }
        for result in results {
            if current.get(&result.source) == Some(&true)
                && let Some(record) = self.records.get_mut(&pair(result))
            {
                // A provider names a pair once in a Find. Of two results that differ in the label, the last one counts,
                // and the caller reads the other.
                record.held.label = result.label;
                record.named_by = Some(self.finds);
            }
        }
    }

    /// The record held for `result`, where the latest Find named its pair with its label.
    pub(crate) fn beside(&self, result: &FindResult) -> Option<HeldContent> {
        let Record { held, named_by } = self.records.get(&pair(result))?;
        (*named_by == Some(self.finds) && held.label == result.label).then(|| held.clone())
    }
}

/// The pair a Find's result names.
fn pair(result: &FindResult) -> Pair {
    (result.source.clone(), result.key.clone(), result.revision)
}
