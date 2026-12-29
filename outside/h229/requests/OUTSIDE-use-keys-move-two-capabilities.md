OUTSIDE use: of the four capabilities two have a key of their own, and four documented keys each turn a second capability with the one they name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability). The lead asked: turn each capability off and on by the setting the documents name, and look for a setting that changes nothing or that changes a second capability with it. The build: the default branch at `0ecf6da830e4`, installed by the README's Install block; Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model; each key set in the user file of a cell of its own (a data root, a configuration home and a repository each), then taken out again on the same data root with no daemon restart. The cells' records are named below; the walk is in `OUTSIDE-use-matrix-1`.

**What each key did, in Pi and in OpenCode alike unless said** (✓ works as shipped, ✗ does not run; "tool" is `eidnara_search`, "write" is `eidnara_memory`, "capture" is a sentence typed in passing that the next session's block holds, "fold" is a summary in a request of the long session):

| The key, set to its off value (README line) | tool | write | capture | fold | What else moved |
|---|---|---|---|---|---|
| as shipped (`pi-ship`, `oc-ship`) | ✓ | ✓ | ✓ | ✓ | |
| `memory.enabled: false` (L1445; `*-memoff`, and the project's file, `*-projmem`) | ✗ `Error: Memory is disabled by configuration (memory.enabled = false in your own file …)` | ✗ the same error | ✗ 0 extraction requests | not walked | the block is gone; `/eidnara-memory-mark list`: `Eidnara Memory: Unavailable` |
| `memory.auto_capture: false` (L1446; `*-capoff`, `*-projcap`) | ✓ | ✓ (search only) | ✗ 0 extraction requests | not walked | **the person's only road to a sentence that the next session is given unasked is gone**: the agent's write "has no line of its own in `<project-memory>`", and the list's advice is `state it yourself in a plain sentence (memory capture and the block must be on)` |
| `memory.auto_inject.enabled: false` (L1447; `*-injoff`) | ✓ | ✓ | stored, and not given: the next session's request held no block | not walked | the list still says `block: User stated: …` of the rule, with the legend `"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.` |
| `compaction.enabled: false` (L1450; `*-compoff`) | ✓ | ✓ | ✓ | ✗ 0 summarizer requests | `eidnara_reduce` leaves the request's tool list; in Pi, Pi compacts by itself (turn 15); **in OpenCode nobody compacts** (10 of 26 turns refused): `OUTSIDE-use-opencode-fold-off-stops-at-window` |
| `history_summarizer.disable: true` (L1452; `*-sumdis`) | ✓ | ✓ | ✗ 0 extraction requests; `12 messages wait to be read for memory` | ✗ 0 summarizer requests | **two capabilities with one key**, as the row says ("no history is folded and no memory is taken from new messages"); `eidnara_reduce` gone; OpenCode stops at the window as above; behind the key's removal the messages that waited were read |
| no `history_summarizer.model` (Enter alone at setup; `pi-nosum`, `oc-nosum`) | ✓ | ✓ | ✗ waits: `154 messages wait to be read for memory` | ✗; the harness compacts by itself (in OpenCode setup then writes `"compaction": {"auto":true}`) | two capabilities hang on one unset key, as L457-458 and L647 say |
| `"enabled": false` (L1190; `*-alloff`) | ✗ no tool of Eidnara's in the request | ✗ | ✗ | not walked | in OpenCode each command of Eidnara's answers `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.",…}}` |
| `memory.auto_search.enabled: false` (L1449; `*-asoff`) | ✓ | not walked | not walked | ✓ | the `<eidnara-search-hint>` behind a typed line that shares words with the folded history is gone (428 or 429 bytes) |

Every key came back on its removal: a new session (Pi) or a new server (OpenCode) on the same data root did again what the shipped cell did (behind `history_summarizer.disable` the sentences that had waited were read as well, in one batch, and my script's extractor names no replacement inside a batch, so that block held the release rule and the main rule both), and Pi printed once `Eidnara takes what you say into memory again. It was off, and your configuration file (most likely /…/eidnara.jsonc) turns it off no longer. Capture passes over what you said while it was off. If you want it off, set memory.auto_capture to false in that file.` No key that I set changed nothing.

**The counts.**

- Capabilities with a key of their own: 2 of 4 (automatic capture: `memory.auto_capture`; history editing: `compaction.enabled`). Tool access and the agent's memory tool have none: `assets/eidnara.schema.json` holds no key for either tool, and the only keys that stop them are `memory.enabled`, which takes capture and the block with it, and `"enabled": false`, which takes everything. A person who wants the agent to search and not to write, or the reverse, has no setting.
- Keys that turned a second capability with the one they name: 4 of the 7 walked. `history_summarizer.disable` (fold and capture; the README says so). `memory.auto_capture` (capture, and with it the only memory write that reaches the next session unasked; the README says it in pieces, L35-37 and L122-123, and not at the key). `compaction.enabled` (the fold, the `eidnara_reduce` tool, and in OpenCode the session's only compaction; the last is said in two other sections). `memory.enabled` (three of the four at once; its row says "cross-session memory as a whole").
- Keys that change nothing: 0 of 7.
- Harnesses in which a key's off state differs: 1 key (`compaction.enabled`, and with it `history_summarizer.disable`): Pi goes on, OpenCode stops.

**Where it stands.** The README's table of keys, L1443-1452, has the columns "Key", "Default", "Effect"; it names one capability a row. The schema: `assets/eidnara.schema.json` (`memory`: `auto_capture, auto_inject, auto_promote, auto_search, enabled, git_commit_indexing, injection_budget_tokens, pasted_text, retrieval_count_promotion_threshold, statement_reading`; `compaction`: `enabled`). The tools are registered by the plugins whenever they run (`packages/pi-plugin`, `packages/opencode-plugin`).

**What I would change.** (1) In the table that the ticket in work generates, give each capability its key, or "no key of its own", so that the reader of "tool access" and "memory writes" sees that they are switched together with memory. (2) In the README's table of keys, add to each row what it takes along: at `memory.auto_capture`, "with `false` no rule of yours reaches a later session's block, since the agent's `eidnara_memory` writes for search alone"; at `compaction.enabled`, "also takes `eidnara_reduce` away; in OpenCode run setup again"; at `history_summarizer.model`, "unset: no fold and no capture". (3) Whether the two tools should have keys is the owner's call; the run shows only that today they have none.

**Limits.** One run a cell. The off values were set in the user file, and `memory.enabled` and `memory.auto_capture` also in a project's file; other spellings that the README lists were not walked. "Not walked" cells had no long session. The model is a script.
