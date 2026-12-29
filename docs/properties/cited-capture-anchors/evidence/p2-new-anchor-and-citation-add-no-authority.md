# p2-new-anchor-and-citation-add-no-authority

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), proposed obligation for N6 and constraint C2, activated by the U3 ticket [#1135](https://github.com/ahrav/eidnara/issues/1135).

## Evidence trail

Admission is `(ModelInference, AssistantInference)` for every capture decision (`crates/daemon/src/kernel_routes/commit.rs:601`). A decision the writer finds eligible for approval (`crates/daemon/src/memory_capture.rs:6394`; `user_attributed` at `:3116` names the same predicate), a memory that quotes whole sentences of a user message or, for a source extracted on a route with `memory.statement_reading.enabled` (the writer reads the judgement from the frozen plan) (explicit-config-only), words that a statement reading judged to stand alone and that lie in text the user wrote, outside every code fence, tag block, and one-line markup element, which stand inside one plain-prose paragraph of the message (`Prose::in_a_paragraph`) or, judged to stand alone, on no quoted line of a message of one block (`Prose::is_one_block`: one run of non-blank lines with no code fence and no tag block, tag line, or one-line markup element, and no line that holds a line break beside its own ending), whose source is a user message held whole under its own id (`states_whole_message`), whose stored text is the label `User stated: ` and the quotation alone (`stores_the_quotation_alone`), and whose frozen speaker is the user, which holds only when every proposal of its source that quotes part of the quotation, as proposed, names the user (each quotation compared without its edge whitespace, with one `.` or `!` that directly follows an occurrence of a quotation ending in neither, at every occurrence in the message, against the quotations that name `other` or no speaker), and the sentence it was widened into holds, at every occurrence, no text a proposal that names `other` or no speaker quotes, so that a run of sentences joined from such quotations and sentences, with their closing marks and the whitespace between them, holds no such text either, and whose lifetime class is `lasting`, `unsettled`, `current_work`, or absent, is admitted under `Approve` on its statement record (`:6678`) when the Kernel accepts that record and the `Approve` admission that rests on it, and every other decision written from a proposal under `Other`. When the Kernel's admission policy refuses the approving commit at a statement record or at the admission that rests on it, `publish_captured_memories` commits the same plan with every decision written from a proposal under `Other`, so admission depends on attribution and on the approval outcome. A contest or settlement rewrite of an existing approved statement admits its successor on that statement's existing approval in either attempt. An end rewrite of live work in progress admits its successor under `Other` and retires the statement record (`rewrite_statement`, `crates/daemon/src/memory_capture.rs:5251-5255`), so it removes an approval and grants none. The lifetime class can only withhold approval: the class `request` or `status` moves a whole-sentence quotation from `Approve` to `Other` and raises no decision. So can the place: a quotation outside the plain-prose paragraphs, unless a reading judged it to stand alone in a message of one block and it is on no quoted line, is withheld from `Approve`, so a decision written for it is admitted under `Other`, one that repeats an approved row or names the row that holds it writes no decision, and the publication of a stored plan judges it again (`a_stored_plan_keeps_the_links_of_plain_paragraphs_alone`). The anchor is a parent row and the citation is a decision event; neither is an input to `user_attributed` or `record_admission`, and the decision row's class stays its own because `decisions.evidence_id` is empty.

## Failure scenario

A citation that raised maturity would let a model raise its own authority by quoting a captured message.

## Timing windows and dependencies

None.

## What a test must construct

Cited and uncited whole-sentence quotations, and cited fragments, in one session, compared on admission columns and served visibility per attribution (`crates/daemon/src/source_capture_tests.rs:3636`).

That test submits every proposal with the speaker `user` and no lifetime class (`submission_for` at `crates/daemon/src/source_capture_tests.rs:3439`). A cited and an uncited whole-sentence quotation classed `request` or `status`, compared on the same columns, remain to be constructed, and so do quotations of a message of several blocks.

## Investigation log

### Q: Do the admission rows differ between cited and uncited decisions?

- Sources examined: `admission_decisions` rows in the end-to-end test.
- Findings: Within each attribution the distinct set of (source, taint, maturity, effective maturity, elevated support) has one member: the whole-sentence quotations, cited or not, share the approved row, and the fragments share the candidate row.
- Missing evidence: none.
- Conclusion: resolved with answer.
