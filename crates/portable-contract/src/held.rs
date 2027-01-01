//! What a client holds of the records its Reads answered, for the life of one binding.

use std::collections::HashMap;
use std::fmt;

use crate::{
    Attribution, Coverage, FindAnswer, FindBody, FindResult, Freshness, HOST_RECORDS_SOURCE, Label,
    MAX_LIST_ENTRIES, MemoryContent, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply,
    SourceReport, WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};

/// The most bytes of text a client holds: each record's source, key, three text fields, source kind, lineage, author and
/// the principal it applies to.
const MAX_HELD_BYTES: usize = 8 * 1024 * 1024;

/// What a source, a key and a revision name, as a Read of this binding answered it, beside a later Find's result
/// that names the same three. It is no `content` answer of a Read: it does not say that the pair is still current.
///
/// It stands for the binding's life alone, so a host keeps none of it past the next Bind, a `missing` for its key, the
/// `written` or `unavailable` of its `retire`, a `denied` of a Read or in a Find's report for its source, an `end` of its
/// source or of the binding, or the gateway's end. It carries no scope: a host shares it no further than the binding. Its
/// `Debug` form holds the memory's text.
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
    /// What a later answer for the pair is held to beside `held`.
    attribution: Attribution,
    /// The number of the last Find that named the pair in a source it reported current.
    named_by: Option<u64>,
    /// What the record counts of the holder's `bytes`.
    bytes: usize,
}

impl Record {
    /// Whether `result`, a Find's of the record's pair, says nothing else of it than the Read did.
    fn agrees_with(&self, result: &FindResult) -> bool {
        let stated = result.provenance.as_ref();
        stated.is_none_or(|stated| *stated == self.attribution)
    }
}

/// The records one binding's Reads answered, by their pairs.
#[derive(Default)]
pub(crate) struct Held {
    records: HashMap<Pair, Record>,
    /// How many Finds came since the holder was last emptied. A record stands beside the latest one's results alone.
    finds: u64,
    /// The bytes of `records` under [`MAX_HELD_BYTES`]; the bound itself once the provider has contradicted itself
    /// or the host has ended the binding, or more sources than a Bind lists.
    bytes: usize,
    /// The sources that an `end` of this binding named: nothing of them is held again before the next Bind.
    ended: Vec<String>,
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
    /// Keeps the record that `reply` answers for `request`: a `content` answer, which the client delivers at the
    /// revision asked for alone, where the record fits beside what is held. A pair that is held already keeps its
    /// record. Where the answer differs from
    /// it, the provider has broken the rule that a pair names one content, one scope, one author and one principal it applies
    /// to, and nothing it answers is held any more. Nothing is kept of a source that an `end` named.
    ///
    /// An answer that takes a record from the binding withdraws what is held of it, as the contract has a caller do:
    /// a `missing` drops what is held under the request's source and key, at every revision, and a `denied` what is
    /// held under its source. What is dropped is compared with no later answer: the pair is then held as new.
    pub(crate) fn keep(&mut self, request: &ReadRequest, reply: &Reply<ReadAnswer>) {
        let Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) = reply
        else {
            return;
        };
        let (revision, content, provenance) = match outcome {
            ReadOutcome::Content {
                revision,
                content,
                provenance,
            } => (revision, content, provenance),
            ReadOutcome::Missing => return self.drop_key(&request.source, &request.key),
            ReadOutcome::Denied => return self.drop_where(|pair| pair.0 == request.source),
            ReadOutcome::Changed { .. } | ReadOutcome::Unavailable => return,
        };
        if request.source == HOST_RECORDS_SOURCE || self.ended.contains(&request.source) {
            return;
        }
        let (source_kind, lineage) = (&provenance.source_kind, &provenance.lineage);
        let attribution = provenance.attribution();
        let pair = (request.source.clone(), request.key.clone(), *revision);
        if let Some(record) = self.records.get(&pair) {
            let held = &record.held;
            if (&held.content, &held.source_kind, &held.lineage) != (content, source_kind, lineage)
                || record.attribution != attribution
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
        let names = [&attribution.author, &attribution.applies_to];
        let texts = texts.into_iter().chain(names.into_iter().flatten());
        let bytes = texts.map(String::len).sum::<usize>();
        if self.bytes + bytes > MAX_HELD_BYTES {
            return;
        }
        self.bytes += bytes;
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
                attribution,
                named_by: None,
                bytes,
            },
        );
    }

    /// Withdraws what is held of the record that `reply` says is gone, or leaves open that it is: `missing`, and where
    /// `request` retires it `written` and `unavailable`, the client's own among them. A `denied` can be of the `write`
    /// alone, so it withdraws nothing.
    pub(crate) fn withdraw(&mut self, request: &WriteRequest, reply: &Reply<WriteAnswer>) {
        let outcome = match reply {
            Reply::Answer(WriteAnswer {
                body: WriteBody::Answered(outcome),
                ..
            }) => outcome,
            Reply::Answer(_) => return,
            Reply::Unavailable => &WriteOutcome::Unavailable,
        };
        let is_gone = match outcome {
            WriteOutcome::Missing => true,
            WriteOutcome::Written { .. } | WriteOutcome::Unavailable => {
                matches!(request.form, WriteForm::Retire(_))
            }
            WriteOutcome::Changed { .. } | WriteOutcome::Denied => false,
        };
        if let Some((key, _)) = request.form.pair().filter(|_| is_gone) {
            self.drop_key(&request.source, key);
        }
    }

    /// Drops what is held under `key` in `source`, at every revision.
    fn drop_key(&mut self, source: &str, key: &str) {
        self.drop_where(|pair| (pair.0.as_str(), pair.1.as_str()) == (source, key));
    }

    /// Drops the records whose pairs `gone` names, and their bytes. A holder that keeps nothing more before the next
    /// Bind holds no record, and stays so.
    fn drop_where(&mut self, gone: impl Fn(&Pair) -> bool) {
        let dropped = self.records.extract_if(|pair, _| gone(pair));
        self.bytes -= dropped.map(|(_, record)| record.bytes).sum::<usize>();
    }

    /// Takes an `end` that the host is about to write: drops what is held under `source`, and keeps nothing of that
    /// source again; for an `end` that names no source, or once more sources are ended than a Bind can list, drops
    /// every record and keeps none before the next Bind. It asks no answer, since nothing lifts the host's rule for
    /// the handle once the `end` is written.
    pub(crate) fn end(&mut self, source: Option<&str>) {
        match source {
            Some(source) if self.ended.iter().any(|ended| ended == source) => {}
            Some(source) if self.ended.len() < MAX_LIST_ENTRIES => {
                self.drop_where(|pair| pair.0 == source);
                self.ended.push(source.to_owned());
            }
            // Emptied and full, as behind a provider that contradicted itself.
            _ => {
                *self = Self {
                    bytes: MAX_HELD_BYTES,
                    ..Self::default()
                };
            }
        }
    }

    /// Takes `reply` as the latest Find's: no earlier Find's names stand behind it, and a reply that is no found
    /// answer names nothing. The client delivers a found answer that reports each source once and names a pair once.
    /// What is held under a source that the answer reports `denied` is dropped, whatever the cause of that word.
    pub(crate) fn name(&mut self, reply: &Reply<FindAnswer>) {
        self.finds += 1;
        let Reply::Answer(FindAnswer {
            body: FindBody::Found { results, sources },
            ..
        }) = reply
        else {
            return;
        };
        for report in sources {
            if matches!(report.coverage, Coverage::Denied) {
                self.drop_where(|pair| pair.0 == report.source);
            }
        }
        let current = |report: &SourceReport| {
            matches!(
                report.coverage,
                Coverage::Complete { freshness } | Coverage::Partial { freshness, .. }
                    if freshness == Freshness::Current
            )
        };
        for result in results {
            let report = sources.iter().find(|report| report.source == result.source);
            if report.is_some_and(current)
                && let Some(record) = self.records.get_mut(&pair(result))
                && record.agrees_with(result)
            {
                record.held.label = result.label;
                record.named_by = Some(self.finds);
            }
        }
    }

    /// The record held for `result`, where the latest Find named its pair with its label, and neither that Find nor
    /// `result` says anything else of it than the Read did.
    pub(crate) fn beside(&self, result: &FindResult) -> Option<HeldContent> {
        let record = self.records.get(&pair(result))?;
        (record.named_by == Some(self.finds)
            && record.held.label == result.label
            && record.agrees_with(result))
        .then(|| record.held.clone())
    }
}

/// The pair a Find's result names.
fn pair(result: &FindResult) -> Pair {
    (result.source.clone(), result.key.clone(), result.revision)
}
