# p2-cited-evidence-is-never-retired-or-swept

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S2, touchpoints C12, AC12, and OQ2-6 (cited capture evidence stays pinned for the life of the memory, owner decision 2026-10-25).

## Evidence trail

`crates/kernel/src/slice/write.rs#EVIDENCE_CITED_SQL` is true when a live observation, live decision, decision event of a live decision, or live asserted edge names the evidence. `crates/kernel/src/slice/write.rs#retire_evidence` refuses while it holds. `crates/kernel/src/local_file.rs#expire_harness_captures` selects expired `harness_capture` rows that no live MemoryReviewer hold pins, retires the live descriptors of each, keeps the evidence where another live row still cites it, and re-checks at retirement so a row that such a hold pinned after selection is kept. A search projection's source hold and a backup's pin keep the artifact's bytes and no row, since [#2507](https://github.com/ahrav/eidnara/issues/2507).

`session.delete` is a further path that retires evidence, since [#2026](https://github.com/ahrav/eidnara/issues/2026). `crates/daemon/src/source_capture.rs#retire_page` retires a page's descriptors and then, in the same commit, each evidence object they name for which `crates/kernel/src/slice/write.rs#evidence_standing` answers `retirable`, the negation of the same predicate read inside the writer's transaction (`crates/daemon/src/harness_sources.rs#retire_uncited_evidence`, which the erase of a record uses too). Evidence whose descriptor ended earlier is listed by `crates/kernel/src/source_descriptor.rs#captures_without_live_descriptor`, which leaves out what the predicate holds, and is judged again in the commit. The deletion reads no pin: a hold keeps the artifact's bytes from the collector and not the row, as behind an erase.

The erase of a record and the delete of a project's records are two further paths, since [#2286](https://github.com/ahrav/eidnara/issues/2286). Behind the commit that retires the records, `crates/daemon/src/kernel_routes/erase.rs#retire_claims` lists each capture that a revision or a copy of an erased record cited and that no live row cites, by `crates/kernel/src/source_descriptor.rs#uncited_captures_of_decision`, which reads the same predicate, and retires each through `retire_uncited_evidence`, which judges it again in the commit. So an erase ends a capture where it ends the last citation, behind the end of its descriptor. It ends none that another project holds, and none whose project the store does not tell (`crates/kernel/src/evidence_holder.rs#holds`).

Each further end of a capture's last citation is one more path, since [#2390](https://github.com/ahrav/eidnara/issues/2390): the correction or the retirement of the last citing memory, and a later revision or a further run that retires the descriptor of a capture whose memory ended before. In each maintenance pass, behind the expiry sweep, `crates/daemon/src/memory_reviewer/lifecycle.rs#end_uncited_captures` retires one page of what `crates/kernel/src/source_descriptor.rs#captures_past_their_last_citation` lists: each live capture that a decision of the project that holds it once cited, by its own row or by an event, or that any decision cited and whose source descriptor the deletion of that project's session ended, for which the same predicate does not hold, and that no hold of a memory review, of its run or of its proposal, covers. A live source descriptor is a live observation under the predicate, so the present text of a session that stands is left out, and so is a capture that no decision ever cited. An earlier revision or a first tool output that a decision of its own project once cited is listed also in a session that stands; one that decisions of another project alone cited is not. The commit lists the page anew inside the writer's transaction, and rolls back where that page is empty. An id that the retirement would refuse is left out of the page. A review reads a message through its live row. A backup and a search projection read the file, so their holds keep the artifact's bytes and not the row, as at the expiry sweep and behind a deletion.

## Failure scenario

A sweep that retired a cited message would leave every capture citation pointing at a retired row. So would a deletion of the message's session that retired each capture of it, cited or not, and an erase that retired each capture its record cited, also one that another live memory cites or whose session stands. So would a maintenance pass that went by the end of one citing memory and not by what still cites the capture.

## Timing windows and dependencies

A citation committed after the sweep selected the row and before it retired it, or after a deletion or an erase listed the row and before its commit. The same of a citation, or a memory review's hold, behind the read of a maintenance pass and ahead of its commit.

## What a test must construct

A `harness_capture` row past `retain_until` cited by a live decision event; a MemoryReviewer hold added after selection; a retirement attempt while cited; a deleted session with one capture that a live decision cites, one that nothing cites, and one whose descriptor a later run of its tool call retired; an erased record that cites a capture beside another live memory, one of a session that stands, and one whose session was deleted or whose descriptor expired; a corrected and a retired memory that cited the capture of a deleted session, beside one that a second live memory, a stale memory, a correction or a memory review's hold keeps, one that a search projection's hold covers for 30 days, one that a backup's pin covers, and beside an earlier revision and a first tool output of a session that stands.

## Investigation log

### Q: Does a maintenance pass keep the cited evidence and end what lost its last citation?

- Sources examined: `crates/daemon/src/memory_reviewer/lifecycle.rs#end_uncited_captures`; `crates/kernel/src/source_descriptor.rs#captures_past_their_last_citation`; the tests of `crates/daemon/tests/workspace_lifecycle/evidence.rs` that `existing-checks.md` lists for a maintenance pass, read at the branch of #2390.
- Findings: Behind the correction or the retirement of the last citing memory one pass retires the capture of a deleted session, and that pass, or a later one where the collector's walk of the commits is behind, asks the collector for its file. The capture that a live descriptor, a second live memory, a stale memory or a correction cites, or that a memory review's hold covers, is live and read, and is retired once that has ended. The one that the hold of a search projection or a backup alone covers is retired, and its file goes behind the next rebuild or the pin's release. One that a row comes to cite, or a review to hold, between the pass's read and its commit stays.
- Missing evidence: a test of a capture that a live asserted edge alone cites; the shared predicate covers it, by reading.
- Conclusion: resolved with answer.

### Q: Does an erase keep the cited evidence and end the rest?

- Sources examined: `crates/daemon/src/kernel_routes/erase.rs#retire_claims`; the tests of `crates/daemon/tests/workspace_lifecycle/evidence.rs` that `existing-checks.md` lists for an erase and a project's delete, read at the branch of #2286.
- Findings: Behind the erase the capture of a session that stands, and one that another live memory cites, of the project or of another one, is live and read. The capture that only the erased record cited, whose session was deleted or whose descriptor expired, is retired. Cited evidence of another retention class is read behind it.
- Missing evidence: a test in which a row comes to cite a capture between the erase's listing and its commit; the commit reads the predicate again, by reading.
- Conclusion: resolved with answer.

### Q: Does the deletion of a session keep the cited evidence and end the rest?

- Sources examined: `crates/daemon/src/source_capture.rs#retire_session_pages`; `crates/daemon/src/source_capture_tests.rs#session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`; `crates/daemon/src/source_capture_tests.rs#session_delete_retires_only_its_own_captures_and_recovers_a_stop_between_pages`, read at the branch of #2026.
- Findings: Behind the deletion the capture that a live decision cites is live and read, each other capture of the session is retired, that of a replaced run included, and a deletion behind the decision's end retires the cited one too. No capture of another session, project, or harness is retired.
- Missing evidence: a test in which a row comes to cite a capture between a deletion's listing and its page's commit; the commit reads the predicate again, by reading.
- Conclusion: resolved with answer.

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined: `crates/kernel/tests/kernel_source_descriptors.rs#retiring_evidence_invalidates_uncited_evidence_and_refuses_cited_evidence`; `crates/daemon/tests/harness_sources.rs#harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages`; `crates/kernel/src/local_file.rs#a_harness_capture_pinned_after_it_was_selected_for_expiry_is_kept`, `crates/kernel/src/local_file.rs#a_refused_harness_capture_rolls_back_alone_inside_its_page_commit`, read at the branch that adds this part (base `3a3b916b7`).
- Findings: Each cited name is a test of its file.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Did the expiry test move?

- Sources examined: `crates/daemon/tests/harness_sources.rs` at `a0e3f2993` and at the branch tip.
- Findings: `harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages` moved from line 3331 at `a0e3f2993` to 3482 at `a734661b6`, and sits at line 3500 at HEAD.
- Missing evidence: none.
- Conclusion: resolved with answer: the record cites the current line.
