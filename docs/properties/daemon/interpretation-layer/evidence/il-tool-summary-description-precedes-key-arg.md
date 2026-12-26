# il-tool-summary-description-precedes-key-arg

<!-- line anchors: pinned -->

## Discovery trigger

Issue #1105 Part A evaluation (gap): the summary line's precedence and truncation
are golden-visible and `display_arg` had to reproduce them.

## Evidence trail

- `format_tool_summary` (`crates/daemon/src/history_summarizer_chunk.rs:1326-1338`):
  a string `description` that is not blank renders `TC: {description}`; otherwise
  `extract_key_arg` renders `TC: {name}({key_arg})`; otherwise `TC: {name}`;
  then `normalize_text`.
- `extract_key_arg` (`crates/daemon/src/chunk_text.rs:122-127`) uses
  `display_arg`; a path shows its last 60 scalar values behind `…`
  (`crates/daemon/src/chunk_text.rs#end_of_path`), a pattern or a query its
  first 60 ahead of `…` (`crates/daemon/src/chunk_text.rs#truncate_arg`). Each
  ends first at a web address that is not plain
  (`crates/daemon/src/plain_address.rs#plain_end`).
- Callers: `history_summarizer_chunk.rs:1290`, `:1295` (through
  `call_summary`), `crates/daemon/src/boundary.rs:1860`, `:1867`,
  `crates/daemon/src/tool_outcome.rs:437`, `:456`. The callers through
  `call_summary` reach `format_answered_call` since D86.
- `crates/daemon/src/history_summarizer_chunk.rs#format_answered_call` is the
  call half of a result's digest. Behind the key argument it takes
  `crates/daemon/src/chunk_text.rs#extract_command`: the redacted `command` up
  to its first `<<` or to its first web address that is not plain,
  or else the `url` without its query, cut to 140 scalar values plus `…`.
- Reachability: the summarizer path needs a model chain (`catalog.md`,
  Reachability classes).
- Tests: `history_summarizer_chunk.rs:3581` (description and key-argument
  arms, on separate inputs), `:3520`;
  `crates/daemon/src/lib.rs:20075`
  `history_summarizer_boundary_construction_matches_owned_reference`, which
  expects `TC: bash` (`lib.rs:20338-20344`) for a call whose input holds only
  `command` (`lib.rs:26936`), the bare-name arm;
  `crates/daemon/src/tool_vocabulary_tests.rs:66` (the cut);
  `crates/daemon/src/boundary.rs:3211`, the only input holding both a
  description and a key argument, whose differential comparison formats both
  sides through one function, so it leaves the precedence unasserted.

## Failure scenario

`display_arg` drops the marker or counts bytes instead of scalar values; every
long-path summary line changes and the chunk golden moves.

## Timing windows and dependencies

None.

## What a test must construct

One input holding both a non-empty `description` and a `filePath`, asserting
`TC: {description}`, so the precedence between the first two arms is pinned.

## Investigation log

### Q: Does the description arm include the tool name?

- Sources examined: `history_summarizer_chunk.rs:1327-1332`;
  `history_summarizer_chunk.rs:3600`.
- Findings: no; the arm renders `TC: {description}`. The source record stated
  `name(description)`.
- Missing evidence: none.
- Conclusion: resolved with answer: corrected in the record.

### Q: Why does confidence move from the source's `medium` to `high`?

- Sources examined: the source record in #1105; the code and tests cited above.
- Findings: the source left the locations unverified; this pass read `format_tool_summary` and every caller at `41d889ea4`, and `history_summarizer_chunk.rs:3581`, `crates/daemon/src/lib.rs:20075` (line 19639 at `41d889ea4`), and `crates/daemon/src/tool_vocabulary_tests.rs:66` exercise all three arms on separate inputs.
- Missing evidence: none for the confidence level; an `Exercised` gap, where
  the record names one, stays open.
- Conclusion: resolved with answer.
