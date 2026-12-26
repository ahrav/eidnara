# il-path-arg-key-order-first-match

<!-- line anchors: pinned -->

## Discovery trigger

Issue #1105 Part A lens pass (architecture and data flow): three sites each held an
ordered key list, and the lists diverged.

## Evidence trail

- After U4 the lists are module constants: `PATH_KEYS`
  (`crates/daemon/src/tool_vocabulary.rs:41`), `DISPLAY_PATH_KEYS` (`:43`),
  `DISPLAY_SYMBOL_KEYS` (`:45`). `pattern` and `query` have moved to
  `crates/daemon/src/tool_vocabulary.rs#DISPLAY_TEXT_KEYS` since, between the two.
- `first_string` (`tool_vocabulary.rs:166-170`) returns the first key whose
  value is a string.
- `path_arg` (`tool_vocabulary.rs:174-176`) serves wire extraction
  (`crates/daemon/src/wire.rs:646-648`, called at `wire.rs:540`) and edit
  supersession (`crates/daemon/src/selection.rs:649`).
- `display_arg` (`tool_vocabulary.rs:187-191`) serves `extract_key_arg`
  (`crates/daemon/src/chunk_text.rs:122-127`), which shows the last 60 scalar
  values of a longer path and the first 60 of a longer pattern or query.
- `crates/daemon/src/tool_vocabulary_tests.rs:66` pins seventeen inputs at both
  queries, including `{"path": "p", "file_path": "f"}` (path `f`, display `p`)
  and `{"file_path": "src/a.rs"}` (display `None`).

## Failure scenario

An OpenCode or Pi tool passes `file_path`. Edit supersession and the wire see
the path; the summary line shows `TC: name` with no argument.

## Timing windows and dependencies

None.

## What a test must construct

Covered by `tool_vocabulary_tests.rs:66`.

## Investigation log

### Q: Did U4 change any site's list?

- Sources examined: the U4 diff of `selection.rs`, `wire.rs`,
  `chunk_text.rs`; `tool_vocabulary.rs:41-45`; the empty testdata diff
  `git diff a91dbc2b6 97afdaff1 -- crates/daemon/testdata`.
- Findings: the selection and wire lists were equal and became `PATH_KEYS`;
  the chunk lists became the two display lists unchanged.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Is the display list's omission of `file_path` intended?

- Sources examined: `72f35b64d`, which introduced the lists together; #1072.
- Findings: no commit message or comment states a reason; U4 preserved it.
- Missing evidence: an owner decision.
- Conclusion: needs human input.

### Q: Which of the three sites run under `DaemonConfig::default()`?
- Sources examined: `crates/daemon/src/config.rs:301`, `:327`, `:378-382` in the
  current tree, corrected by symbol from lines 191, 211, and 233 to 239;
  `crates/daemon/src/transform.rs:2854`, `:3352-3353`;
  `crates/daemon/src/selection.rs:958`, `:980`.
- Findings: wire extraction only. `apply_additive_only` projects the window
  (`transform.rs:2854`), which flattens every `ToolCall` through `path_arg`.
  Edit supersession runs inside selection, on the fold path, and only with
  `smart_drops` set (default false) and a reclaim batch or ride. The
  summary line needs a model chain.
- Missing evidence: none.
- Conclusion: resolved with answer: `default-production` through wire
  extraction; the record states each site's class.

### Q: Does the per-site table pin every required input?
- Sources examined: `crates/daemon/src/tool_vocabulary_tests.rs:69-100`.
- Findings: no. The table holds `{"pattern": "x*"}` alone and no input that
  pairs `pattern` with `filePath`, so the display precedence between them is
  not asserted.
- Missing evidence: a table row `{"pattern": "p", "filePath": "f"}`.
- Conclusion: resolved with answer: `Exercised` is `partial`.
