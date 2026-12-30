//! `kernel.waiting`: whether words that a user typed in the bound project still wait to be read for memory, and
//! whether they touch what the caller is about to answer.
//!
//! A prototype of seat h355, kept on that seat's branch alone. A caller that reads a project's records and holds no
//! session of a harness, such as the portable gateway, learns from it that a record may yet come of typed words. The
//! answer is two booleans. `waiting` says that such words wait. `matches` says that one of the waiting texts holds a
//! term of the query the caller names, as a Find counts terms, or shares a content word with one of the texts the
//! caller names, by the terms that the write-time scorer of the contradiction candidates counts. The answer names no
//! text, no count, no harness, no session and no time.

use portable_contract::TermMatcher;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{KernelOutcome, kernel_response};
use crate::HandlerCore;
use crate::contradiction_candidates::scorer::{DescriptorTerms, SummaryScore};
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

const OPERATION: &str = "kernel.waiting";
/// How many waiting texts of one queue the call reads, newest first. A queue that holds more answers by these.
const MOST_WAITING: u32 = 64;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WaitingRequest {
    /// A Find's query.
    #[serde(default)]
    query: Option<String>,
    /// Texts of a record that a Read is about to answer.
    #[serde(default)]
    texts: Vec<String>,
}

/// Whether `waiting`, a text that a user typed, touches what `asked` names: it holds a term of the query, or it shares
/// a content word with one of the texts, as the write-time scorer of the contradiction candidates counts the terms
/// of a decision that a new statement holds. The scorer's own gate for a candidate asks more than one word; ten
/// wordings of one correction, written by hand, passed it 2 times of 10 and share a word 9 times of 10, so the call
/// tells from one word on. A waiting text that the scorer refuses for its length, and a record's text that it cannot
/// score, count as touched: the call cannot tell.
fn touches(waiting: &str, asked: &WaitingRequest, query: Option<&TermMatcher>) -> bool {
    if query.is_some_and(|terms| terms.matches(waiting)) {
        return true;
    }
    if asked.texts.is_empty() {
        return false;
    }
    let Ok(terms) = DescriptorTerms::new(waiting) else {
        return true;
    };
    asked.texts.iter().any(|text| match terms.score(text) {
        SummaryScore::Candidate { .. } | SummaryScore::Unscorable => true,
        SummaryScore::Below { matched_terms, .. } => matched_terms >= 1,
    })
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_waiting(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, asked) =
            match self.kernel_memory_request::<WaitingRequest>(entry.route, request, OPERATION) {
                Ok(bound) => bound,
                Err(outcome) => return outcome,
            };
        let answer = |waiting: bool, matches: bool| {
            let body = json!({ "waiting": waiting, "matches": matches });
            kernel_response(&KernelOutcome::Available, body)
        };
        // A route whose memory is off or whose workspace is archived answers as a project with no memory.
        let Some(scope) = scope else {
            return answer(false, false);
        };
        let Some(queue) = self.store() else {
            return crate::store_unavailable_error();
        };
        // The queue of the sessions that name no principal, and that of the route's own principal where it names one.
        let own = scope.project.reader_key();
        let shared = scope.project.digest().to_owned();
        let read = super::blocking(move || {
            let mut texts = queue.typed_texts_that_wait(&shared, MOST_WAITING)?;
            if own != shared {
                texts.extend(queue.typed_texts_that_wait(&own, MOST_WAITING)?);
            }
            let query = asked.query.as_deref().map(TermMatcher::new);
            let matches = (texts.iter()).any(|waiting| touches(waiting, &asked, query.as_ref()));
            Ok::<_, memory_store::MemoryStoreError>((!texts.is_empty(), matches))
        })
        .await;
        match read {
            Ok(Ok((waiting, matches))) => answer(waiting, matches),
            Ok(Err(_)) | Err(_) => crate::store_unavailable_error(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WaitingRequest, touches};
    use crate::contradiction_candidates::scorer::{DescriptorTerms, SummaryScore};
    use portable_contract::TermMatcher;

    const DECISION: &str = "User stated: Name every temporary file with the prefix zq17.";
    const CORRECTION: &str = "Name every temporary file with the prefix kw83.";
    const OTHERS: [&str; 2] = ["What is left to do here?", "bedrock peer answer"];

    /// The texts that waited in seat h355's plays, scored by the tree's own write-time scorer against the record that
    /// a host's task had saved: the typed correction overlaps the decision, and neither the question nor the scripted
    /// answer does. A scorer that passed every text, or none, fails it.
    #[test]
    fn the_scorer_tells_a_waiting_correction_from_the_other_waiting_texts() {
        let score = |waiting: &str| {
            let scored = DescriptorTerms::new(waiting)
                .expect("a short text")
                .score(DECISION);
            eprintln!("{waiting:?} against the decision: {scored:?}");
            scored
        };
        assert!(matches!(score(CORRECTION), SummaryScore::Candidate { .. }));
        for other in OTHERS {
            assert!(!matches!(score(other), SummaryScore::Candidate { .. }));
        }
    }

    /// A waiting correction touches the Read of the record it corrects and the Find whose query names a word of it,
    /// also where it is worded anew and shares one word with the record; a waiting question touches neither. A call
    /// that took every waiting text for a match fails the last part, and one that asked the scorer's own gate fails
    /// the reworded correction.
    #[test]
    fn a_waiting_text_touches_the_record_it_shares_a_word_with_and_the_query_whose_term_it_holds() {
        let read = WaitingRequest {
            query: None,
            texts: vec![DECISION.to_owned()],
        };
        let find = WaitingRequest {
            query: Some("temporary file prefix".to_owned()),
            texts: Vec::new(),
        };
        let terms = TermMatcher::new("temporary file prefix");
        for correction in [CORRECTION, "Change that prefix to kw83."] {
            assert!(touches(correction, &read, None));
            assert!(touches(correction, &find, Some(&terms)));
        }
        for other in OTHERS {
            assert!(!touches(other, &read, None));
            assert!(!touches(other, &find, Some(&terms)));
        }
    }
}
