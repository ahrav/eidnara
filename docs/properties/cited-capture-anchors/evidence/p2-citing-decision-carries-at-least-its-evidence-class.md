# p2-citing-decision-carries-at-least-its-evidence-class

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S2, touchpoints C11 and OQ2-10. Contradiction K4 shows the fold would hide row-cited capture memories from auto-inject.

## Evidence trail

`insert_decision_inner` (`crates/kernel/src/slice/write.rs#insert_decision_inner`) replaces the asserted class with that of `cited_class` (`crates/kernel/src/slice/write.rs#cited_class`): the strictest of the asserted class, the live evidence row's `sensitivity_class`, and each class that the project of the decision's scope has given the same bytes, by references live and ended, with those of the rows whose project cannot be read. `insert_observation_inner` applies the same fold. A correction (`crates/kernel/src/slice/write.rs#correct_decision_inner`, `crates/kernel/src/slice/write.rs#correct_observation_inner`) hands `cited_class` the asserted class folded with the class of the row that it replaces. An absent or invalidated evidence row leaves the class as asserted and `require_parents` refuses the insert.

The decision-event path (`crates/kernel/src/slice/write.rs#append_decision_event_inner`) checks evidence liveness and applies no fold, which is why the owner chose event placement for OQ2-10.

## Failure scenario

A `Normal` decision citing `Sensitive` evidence would serve the evidence class through ordinary reads.

## Timing windows and dependencies

None.

## What a test must construct

Evidence stored `Sensitive`, a decision asserted `Normal` citing it, and a read asserting the stored class is `Sensitive` and the served visibility matches.

## Investigation log

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined: `crates/kernel/tests/kernel_slice.rs#a_decision_citing_evidence_is_classified_no_lower_than_that_evidence`, `crates/kernel/tests/kernel_slice.rs#a_decision_serves_no_lower_than_its_cited_evidence_reads_today`; `crates/kernel/tests/kernel_review_acceptance.rs#an_accepted_decision_serves_no_lower_than_the_support_it_cites_reads_today`, read by their lines at the branch that adds this part (base `3a3b916b7`).
- Findings: Each cited line is the first line of the named test or function.
- Missing evidence: none.
- Conclusion: resolved with answer.
