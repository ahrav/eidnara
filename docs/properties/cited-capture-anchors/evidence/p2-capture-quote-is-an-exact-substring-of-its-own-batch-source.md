# p2-capture-quote-is-an-exact-substring-of-its-own-batch-source

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S3, touchpoints C9 and AC5. Refinement R8 corrected the prompt offset.

## Evidence trail

`parse_capture_batch` (`crates/daemon/src/memory_capture.rs:681`) refuses the batch when a row's `message_id` names no batch message or repeats one, unless every batch message has exactly one row: then the rows whose string `message_id` names no batch message are left out unread, and every other row is judged as before. `validate_capture_memories` (`:1517`) refuses a memory whose quote is empty, over `MAX_CAPTURE_MEMORY_BYTES`, or not contained in its own source's text (`:1530`). The system prompt states the rule at `:582`. A refusal fails only the affected source's jobs. For a user message under its own id, `join_sentence_runs` (`:1028`) runs before that validation and gives quotations that follow one another the slice of the same message that spans them, so validation checks the joined quotation.

## Failure scenario

A quote taken from a neighbouring message would cite evidence for a statement the cited source never made.

## Timing windows and dependencies

None.

## What a test must construct

A batch where one memory quotes another message; an invented `message_id`; a duplicate `message_id`; an empty quote; a user message whose quotations join into one statement, whose stored quotation is a slice of that message.

## Investigation log

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined (current locations; first read on the branch based on `3a3b916b7`): `crates/daemon/src/memory_capture.rs:6958`, `:6991`, `:7078`, `:7236`, `:13306`; `crates/daemon/src/lib.rs:27012` (`automatic_capture_rejection_stays_pending_not_successful_empty_memory`, a route-level check that rejected output stays pending).
- Findings: Each cited line is the first line of the named test or function.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Does a test construct quotations that join?

- Sources examined (current location): `crates/daemon/src/memory_capture.rs:10241` (`sentences_quoted_one_by_one_after_a_colon_join_the_statement_they_follow`), read at the branch that adds `join_sentence_runs`.
- Findings: The test parses proposals whose quotations follow one another in a paragraph and compares each stored quotation with the paragraph's text. It is a parse-level check against the source text; it reads no frozen plan.
- Missing evidence: none.
- Conclusion: resolved with answer.
