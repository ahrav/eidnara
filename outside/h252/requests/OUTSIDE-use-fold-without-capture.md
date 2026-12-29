OUTSIDE use: with capture or memory off the fold still sends and stores what is typed, and a rule of the session then stands behind a fold only if the summarizer wrote it down

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h252 (use, usability), the lead's bet "one capability at a time". The lead asked to look for a fold that summarizes typed rules into a stored history while capture is off. It does, in both harnesses, under wish 2 (`memory.auto_capture: false`) and under wish 4 (`memory.enabled: false`, "the product folds my history, and keeps no memory"). The README says the first half of it for capture (L1571, "Turning capture off turns no summary off … what you type is still stored with the session's history") and not at `memory.enabled`. The second half is said nowhere: once capture is off, the block no longer carries a rule of the session across its own fold, so the agent keeps that rule only as far as the summarizer model wrote it down.

**The run.** The default branch at `dceebcec97de25a949d39855d0e9d3b3b5ceecbc`, built and installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, host x86_64; seat h229's rig with a scripted model behind a proxy of mine that logs every request. Each cell a data root, a configuration home and a repository of its own.

**1. What goes out and what is stored while capture or memory is off** (the day of twenty turns; cells `pi-w2`, `oc-w2`, `pi-w4`, `oc-w4`). The long session opens with the typed rule "Always run the linter named quillcheck before a commit." and goes on in turns of 80 KB.

| | Pi, capture off | OpenCode, capture off | Pi, memory off | OpenCode, memory off |
|---|---|---|---|---|
| requests to the extractor | 0 | 0 | 0 | 0 |
| requests to the summarizer, each 162,000 to 168,000 bytes of the session | 4 | 3 | 4 | 3 |
| the summarizer's answer held the rule's words | yes | yes | yes | yes |
| requests of the session that held the summary with the rule | from long turn 5 on | from long turn 6 on | from 5 on | from 6 on |
| `quillcheck` in `context/store.db` and its log behind the day | 40 | 34 | 42 | 33 |
| the summaries' mark in `store.db` and its log | 66 | 56 | 66 | 56 |
| `eidnara_search` behind the fold | `No results found … in the memories of …` and then `A model wrote these summaries. …` / `[messages 1-4] … Always run the linter named quillcheck before a commit.; …` | the same | `Error: Memory is disabled by configuration …` and then the same summaries | the same |
| `/eidnara-status` | `Automatic capture is off: it takes nothing from what you say in this session now.` / `Summaries of this session: 4 calls, 164,461 tokens read, 513 output tokens` | the same sentence; `3 calls, 124,196 tokens read` | `Memory is off (…), and nothing you say in this session is stored as a memory while it is off. …` / `4 calls, 164,233 tokens read` | `Automatic capture is off: …` / `3 calls, 122,974 tokens read` |

So "it takes nothing from what you say" and "nothing you say in this session is stored as a memory" stand beside 3 or 4 model calls that were sent what was said and a store that holds it and a model's rewording of it. Each sentence is true of memories; a person who turned memory off to keep an evening out of the store reads them otherwise. The summaries stay with their session: a new session's search did not return them, and with the key taken out again no extraction request held a word of the off time (0 of 4 cells; cells `*-w2-b`, `*-w4-b`).

**2. The session's own rule behind the fold** (one long session a cell: `Hello.`, the rule, nine turns of 80 KB, an ordinary message, then the question "Which linter do we run before a commit?"; cells `pi-t0`, `oc-t0`, `pi-t2`, `oc-t2`, `pi-t4`, `oc-t4`, `pi-u2`, `oc-u2`). Here the scripted summarizer quotes no message: it answers `The user asked about several modules and the agent described each.` for every span, as a model may that takes the rule for small talk. In the cells `u2` it writes the rule as the fold's own status line, `Constraint (linter-before-commit): Always run the linter named quillcheck before a commit.`

| cell | user file | requests behind the first summary | of them holding the rule | where | the answer to the question |
|---|---|---|---|---|---|
| `pi-t0`, `oc-t0` | as shipped | 8, 6 | 8, 6 | the `<project-memory>` block | `Found 1 result … User stated: Always run the linter named quillcheck before a commit.` |
| `pi-t2`, `oc-t2` | `memory.auto_capture: false` | 8, 6 | 0, 0 | | `No results found for "Which linter do we run before a commit?" in the memories of …` |
| `pi-t4`, `oc-t4` | `memory.enabled: false` | 8, 6 | 0, 0 | | `Error: Memory is disabled by configuration (memory.enabled = false in your own file …) …` |
| `pi-u2`, `oc-u2` | `memory.auto_capture: false`, the summarizer writes a `Constraint` line | 8, 6 | 8, 6 | the summary | `No results found … in the memories of …` / `A model wrote these summaries. …` / `[messages 1-5] … Constraint (linter-before-commit): Always run the linter named quillcheck before a commit. …` |

As shipped the rule has two roads across its session's fold, the block (capture) and the summarizer's line; with capture or memory off it has the one that a model's wording decides, and where that fails the session has lost a rule that its user typed an hour before, with no notice of it (what the four cells were told unasked: that a request went out before the daemon was up, and in OpenCode that the conversation had reached the model's limit and waited for a summary; nothing on the rule). The README's paragraph "A rule in the session in which you said it" describes the block's road alone and does not say that it ends with `memory.auto_capture` or `memory.enabled`; the advice that fits, "Repeat in a message what must still hold", stands in the section on context management.

**Where it stands in the code and the records.** The block's road is `docs/DECISIONS.md` D132 ("A rule comes back to its own session with the summary that takes its message"): behind a summary the daemon asks the Kernel "which lasting statements of this session come from a message that the request does not send", and those have a line in the block. Its reason names the other road and says what it is worth: "There it was gone with its message, unless the summary happened to repeat it. And the summarizer is asked to leave standing rules out of a summary." The lasting statements are capture's, so with `memory.auto_capture` or `memory.enabled` off the question has nothing to bring back, and what is left is the road that D132 was made to stop relying on. D132 lists `compaction.enabled: false` among its limits and not the two memory keys. The summary's own status lines are `crates/daemon/src/history_open_items.rs` (L1-12, `Constraint (key): …`, "a standing limit the user set for the work"); the cells `u2` show that such a line carries a rule where the summarizer writes one.

**What I would change.** In the README, at the rows `memory.auto_capture` and `memory.enabled` or in the paragraph L1571: while Eidnara folds, what is typed is still sent to the summarizer model and stored with the session, and a rule typed in a long session then comes back behind a fold only as the summary words it, so repeat it. In the status, in place of "it takes nothing from what you say in this session now" where the session is folded: "it makes no memory of what you say; the session's history is still summarized by <model> and stored". Whether the fold should carry the user's typed constraints word for word without capture is the lead's to weigh; the run shows the gap, 0 of 14 requests against 14 of 14.

**Limits.** Every cell named was run twice on fresh roots, and the two runs are alike in the entries above that were compared (requests behind the fold, those holding the rule, the answer to the question; for part 1 the requests to the two models and which store held each word; the numbers of words are the first run's); a scripted summarizer, so the run shows what the product does with a summary that holds the rule and with one that does not, and not how often a real summarizer writes the `Constraint` line. Counts of words in files find no compressed text. Records: `out/<cell>.json` for the cells named above, and the proxy's logs, under `~/research/outside/h252/` on the seat's host and on the branch `eid-outside/eid-1/outside-h252-usability` where the push is taken.
