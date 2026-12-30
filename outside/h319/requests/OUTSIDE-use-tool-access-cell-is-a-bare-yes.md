OUTSIDE use: the column "tool access" is the one with a bare "yes": which tools, and what turns them, the table does not say, and three switches of other columns move it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h319 (use, ergonomics). Builds: the newest release's tag `eidnara-2026.12.29` (`64398ec5b`), 25 scripted days, and the tip `b21f05bf5`, 12 days, each installed by the README's Install block; Pi 1.12.0 (one day on 1.8.0) and OpenCode 1.19.6 behind a scripted model; host x86_64; 30 December 05:13 to 05:39 UTC. A day's request log names every tool that each request offered the model (`probe.tools` in the peer's log, `eidnaraTools` in `out/<cell>.json`).

**What the documents promise.** The table (README at `b21f05bf5`): column "Tool access (Eidnara's tools in the harness)", Pi "yes", OpenCode "yes". It is the only column of the two rows with no reason and no key. The release's README has no cell; it names the tools in passing (`eidnara_search` L21, `eidnara_memory` L40, `eidnara_reduce` L155, `eidnara_note` L244, `todowrite` L509) and names a switch for one of them (`"todowrite": { "enabled": false }`).

**What the runs show, as counts of requests that offered the tool.**

| user file | Pi: Eidnara's tools in each request | OpenCode: Eidnara's tools in each request |
|---|---|---|
| as setup leaves it, model named (`ship`) | `eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, `todowrite`: 47 of 47 | `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, `eidnara_search`: 47 of 47 (`todowrite` is OpenCode's own) |
| Enter alone at setup's summarizer question (`nosum`) | the same without `eidnara_reduce`: 47 of 47 | the same without `eidnara_reduce`: 47 of 47 |
| `compaction.enabled: false` | without `eidnara_reduce`: 47 of 47 | without `eidnara_reduce`: 47 of 47 |
| `memory.auto_capture: false` | all five: 47 of 47 | all four: 47 of 47 |
| `memory.enabled: false` | all five: 47 of 47 | all four: 47 of 47 |
| `"enabled": false` | none: 30 of 30 (`read, bash, edit, write`) | none: 30 of 30 |

The two runs of the release agree on every count of this table, and the tip gives the same table.

Three things follow that a reader of "yes" cannot know.

1. **With memory off the memory tools stay on and do nothing.** Under `memory.enabled: false` both tools are offered in 47 of 47 requests, and 16 of 16 calls of them in a day answer, word for word: "Error: Memory is disabled by configuration (memory.enabled = false in your own file …/eidnara.jsonc). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew." OpenCode's system prompt keeps its size (18,592 bytes against 18,588 as shipped and 9,381 with Eidnara off), so its text on the memory tools stays too. Seat h252 found this on the tip of 29 December (`OUTSIDE-use-memory-off-tools-and-guidance-stay`); it holds on the release and on the tip of 30 December, in 6 of 6 days. For the matrix it is the cell where "off" left something on: the documents' one switch for memory turns memory writes and capture off and leaves tool access as it was.
2. **One tool belongs to another column.** `eidnara_reduce` is there where Eidnara folds and gone where it does not (`compaction.enabled: false`, no model named). So "tool access" is five tools or four in Pi and four or three in OpenCode, by a key of the column "history editing". On Pi 1.8.0, where the daemon folds nothing (0 summaries in 8 long turns, and Pi says so once), `eidnara_reduce` is still offered in 47 of 47 requests (`out/pi18-ship-r1.json`).
3. **Nothing in the documents turns tool access off by itself.** `"enabled": false` takes all four capabilities. No key takes the tools and leaves capture or the fold, and no key takes `eidnara_memory` (memory writes) and leaves `eidnara_search`. Of the twelve ordered pairs of the four capabilities, a person can have one on with the other off by a documented key in seven; the five without a key all have tool access or memory writes as the part to be off (the table of pairs stands in `OUTSIDE-use-matrix-2`).

**What I would change.** In the harness files, a reason for `tool_access` as the other cells have one, from which the table is made: for Pi "yes: `eidnara_search`, `eidnara_memory`, `eidnara_note`, `todowrite`, and `eidnara_reduce` where Eidnara folds; they stay listed with `memory.enabled` false and answer an error; only `enabled` false takes them out", for OpenCode the same without `todowrite`. Whether the two memory tools should leave the request under `memory.enabled: false` is h252's finding and not asked again here. A prototype of the words stands on the branch as a patch against the tip `b21f05bf5`, `outside/h319/prototype/matrix-reasons.patch` (four files, 12 lines in and 10 out: a reason for `tool_access` in `pi.json` and `opencode.json`, the reasons of two other cells, and the README's three rows as `support-matrix.ts` then prints them; `bun test packages/e2e-tests/scripts/support-matrix.test.ts` 10 pass, `harness-file.test.ts` and `run-tool-only-harness.test.ts` 80 pass).

**Where it stands.** `packages/e2e-tests/harnesses/pi.json` and `opencode.json` (`capabilities.tool_access` holds `state` alone); `packages/e2e-tests/scripts/support-matrix.ts` prints a reason where the file has one.

**Records.** `out/{pi,oc}-{ship,nosum,capoff,compoff,memoff,alloff}-{r1,r2,t1}.json`, `out/pi18-ship-r1.json`, `out/same-r1-r2.txt`, `out/same-r1-t1.txt`, under `outside/h319/` on the branch `eid-outside/eid-1/outside-h319-ergonomics` and under `~/research/outside/h319/`. Limits: a scripted model that calls a tool where the typed line says `CALL <tool> <json>`, so the counts say what was offered and what a call answered, not what a real model would call; OpenCode without a terminal; the harness's own tool switches (`pi --exclude-tools`, OpenCode's `"tools"`) were not walked, since no document of the product names them.
