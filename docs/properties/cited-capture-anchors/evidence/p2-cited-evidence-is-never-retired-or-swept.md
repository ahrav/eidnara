# p2-cited-evidence-is-never-retired-or-swept

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S2, touchpoints C12, AC12, and OQ2-6 (cited capture evidence stays pinned for the life of the memory, owner decision 2026-10-25).

## Evidence trail

`crates/kernel/src/slice/write.rs#EVIDENCE_CITED_SQL` is true when a live observation, live decision, decision event of a live decision, or live asserted edge names the evidence. `crates/kernel/src/slice/write.rs#retire_evidence` refuses while it holds. `crates/kernel/src/local_file.rs#expire_harness_captures` selects expired `harness_capture` rows that no pin holds, retires the live descriptors of each, keeps the evidence where another live row still cites it, and re-checks at retirement so a pin added after selection is kept.

`session.delete` is a further path that retires evidence, since [#2026](https://github.com/ahrav/eidnara/issues/2026). `crates/daemon/src/source_capture.rs#retire_page` retires a page's descriptors and then, in the same commit, each evidence object they name for which `crates/kernel/src/slice/write.rs#evidence_standing` answers `retirable`, the negation of the same predicate read inside the writer's transaction (`crates/daemon/src/harness_sources.rs#retire_uncited_evidence`, which the erase of a record uses too). Evidence whose descriptor ended earlier is listed by `crates/kernel/src/source_descriptor.rs#captures_without_live_descriptor`, which leaves out what the predicate holds, and is judged again in the commit. The deletion reads no pin: a hold keeps the artifact's bytes from the collector and not the row, as behind an erase.

## Failure scenario

A sweep that retired a cited message would leave every capture citation pointing at a retired row. So would a deletion of the message's session that retired each capture of it, cited or not.

## Timing windows and dependencies

A citation committed after the sweep selected the row and before it retired it, or after a deletion listed the row and before its page's commit.

## What a test must construct

A `harness_capture` row past `retain_until` cited by a live decision event; a pin added after selection; a retirement attempt while cited; a deleted session with one capture that a live decision cites, one that nothing cites, and one whose descriptor a later run of its tool call retired.

## Investigation log

### Q: Does the deletion of a session keep the cited evidence and end the rest?

- Sources examined: `crates/daemon/src/source_capture.rs#retire_session_pages`; `crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`; `crates/daemon/src/source_capture_tests.rs#session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages`, read at the branch of #2026.
- Findings: Behind the deletion the capture that a live decision cites is live and read, each other capture of the session is retired, that of a replaced run included, and a deletion behind the decision's end retires the cited one too. No capture of another session, project, or harness is retired.
- Missing evidence: a test in which a row comes to cite a capture between a deletion's listing and its page's commit; the commit reads the predicate again, by reading.
- Conclusion: resolved with answer.

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined: `crates/kernel/tests/kernel_source_descriptors.rs:1895`; `crates/daemon/tests/harness_sources.rs:3799`; `crates/kernel/src/local_file.rs:806`, `:904`, read at the branch that adds this part (base `3a3b916b7`).
- Findings: Each cited line is the first line of the named test or function.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Did the expiry test move?

- Sources examined: `crates/daemon/tests/harness_sources.rs` at `a0e3f2993` and at the branch tip.
- Findings: `harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages` moved from line 3331 at `a0e3f2993` to 3482 at `a734661b6`, and sits at line 3500 at HEAD.
- Missing evidence: none.
- Conclusion: resolved with answer: the record cites the current line.
