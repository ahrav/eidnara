//! `kernel.waiting`: whether words that a user typed in the bound project still wait to be read for memory.
//!
//! A prototype of seat h355, kept on that seat's branch alone. A caller that reads a project's records and holds no
//! session of a harness, such as the portable gateway, learns from it that a record may yet come of typed words. The
//! answer is one boolean. It names no text, no count, no harness, no session and no time, and it reads the queue's
//! pending index alone.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{KernelOutcome, kernel_response};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

const OPERATION: &str = "kernel.waiting";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WaitingRequest {}

impl HandlerCore {
    pub(crate) async fn handle_kernel_waiting(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let scope =
            match self.kernel_memory_request::<WaitingRequest>(entry.route, request, OPERATION) {
                Ok((scope, WaitingRequest {})) => scope,
                Err(outcome) => return outcome,
            };
        let answer = |waiting: bool| {
            kernel_response(&KernelOutcome::Available, json!({ "waiting": waiting }))
        };
        // A route whose memory is off or whose workspace is archived answers as a project with no memory.
        let Some(scope) = scope else {
            return answer(false);
        };
        let Some(queue) = self.store() else {
            return crate::store_unavailable_error();
        };
        // The queue of the sessions that name no principal, and that of the route's own principal where it names one.
        let own = scope.project.reader_key();
        let shared = scope.project.digest();
        let waits = |project: &str| queue.typed_words_wait(project);
        match waits(shared).and_then(|found| Ok(found || (own != shared && waits(&own)?))) {
            Ok(waiting) => answer(waiting),
            Err(_) => crate::store_unavailable_error(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::contradiction_candidates::scorer::{DescriptorTerms, SummaryScore};

    /// The texts that waited in seat h355's plays, scored by the tree's own write-time scorer against the record that
    /// a host's task had saved: the typed correction overlaps the decision, and neither the question nor the scripted
    /// answer does. It holds no rule of the prototype, which asks the queue alone; it measures what a sharper sign
    /// could rest on. A scorer that passed every text, or none, fails it.
    #[test]
    fn the_scorer_tells_a_waiting_correction_from_the_other_waiting_texts() {
        let decision = "User stated: Name every temporary file with the prefix zq17.";
        let score = |waiting: &str| {
            let scored = DescriptorTerms::new(waiting)
                .expect("a short text")
                .score(decision);
            eprintln!("{waiting:?} against the decision: {scored:?}");
            scored
        };
        let correction = score("Name every temporary file with the prefix kw83.");
        assert!(matches!(correction, SummaryScore::Candidate { .. }));
        for other in ["What is left to do here?", "bedrock peer answer"] {
            assert!(!matches!(score(other), SummaryScore::Candidate { .. }));
        }
    }
}
