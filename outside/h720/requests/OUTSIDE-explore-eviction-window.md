OUTSIDE explore: in the nine milliseconds in which Pi writes the row of Eidnara's eviction, her prompt, her /tree and her /compact are refused

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h720 (explore, fields), for O5.3. Tree `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`, Pi 1.10.0 in process (`AgentSession`, the session interface that Pi's RPC and print modes drive) with the real plugin over the fixture daemon, a scripted faux model, host x86_64. Rig on `eid-outside/eid-1/outside-h720-fields`, cells `D1` to `D7` of `packages/e2e-tests/outside-h720/cells.ts`; records in `~/research/outside/h720/tip/cells/D*.events.jsonl` on the seat's host.

**The moment.** Behind a turn whose request showed a fold, the plugin has Pi compact the session so that the summary stands in Pi's own file (`scheduleEviction` in `packages/pi-plugin/src/index.ts`, `ctx.compact()` behind a `setTimeout` of 0). Over the 80 cells of the matrix the eviction began 15.7 ms behind the turn's end on average (168 of them, the largest 24 ms) and its row was written 9.0 ms later (164, the largest 12 ms). In those 9 ms Pi says of itself that it is compacting. The person did nothing to begin a compaction.

**The run.** From `packages/e2e-tests`: `bun outside-h720/driver.ts <out> <scratch> '^D[1-7]-' 7`, then `bun outside-h720/analyse.ts <out>`. In `D1` to `D5` her act is begun inside Pi's `session_before_compact` of the eviction.

**What I saw, word for word.**

- `D1` a prompt (number 85): "Error: Cannot submit a prompt while compaction is in progress. Wait for compaction to finish and retry." The words are Pi's. The prompt's text stands in no entry of the session and in no later request ("31 messages: H u? 57-84 87 | summaries 1-56": her next prompt, 87, follows answer 84).
- `D2` `/tree` to prompt 41: "Error: Wait for the current compaction or tree navigation to finish before navigating the session tree." She stays where she was; her next prompt goes on at the tip ("31 messages: H u? 57-84 201 | summaries 1-56").
- `D3` Escape (Pi's `abortCompaction`): Pi's `session_compact_failed` follows 7 ms behind the eviction's begin, no row is written, and the eviction is made again at the next turn's end (`session_before_compact`, `session_compact` at step 5). Every request held.
- `D4` a switch of the model: taken; the row is written; every request held.
- `D5` her own `/compact`: the eviction ends in `session_compact_failed`, and her compaction ends with "TypeError: undefined is not an object (evaluating 'this._compactionAbortController.signal')", an error from inside Pi 1.10.0. No row is written by either; the eviction is made again at the next turn's end. Every request held.
- `D6` three prompts with no pause behind each turn's end, and `D7` with 20 ms: every prompt was taken, every request held; the row waited for the next rest.

**What it is and is not.** No message that Pi took was lost, and every request held. What differs from a Pi without Eidnara: a caller of the session interface that sends its next prompt some 16 to 25 ms behind a turn's end can be refused with Pi's words for a compaction that it did not ask for, and must send the prompt again; a person at Pi's terminal is not met by it. Pi's terminal interface keeps a line that is typed while it compacts and sends it behind the compaction (`modes/interactive/interactive-mode.js` of Pi 1.10.0: "Queue input during compaction"), and its RPC mode hands a prompt to the same `session.prompt` that refused it here (`modes/rpc/rpc-mode.js`, `case "prompt"`); both I read in Pi's code and did not run. No sentence of the README speaks of this moment, so no promise is unmet; I read it as a row of the list. The TypeError in `D5` is Pi's own and shows only where two compactions cross.

**What I would change.** One sentence for those who drive Pi by its RPC or print mode: behind a turn in which Eidnara folded, a prompt can be refused for about ten milliseconds with "Cannot submit a prompt while compaction is in progress", and is to be sent again. A larger change (the eviction inside the turn's own end, so that the session is never compacting while it looks at rest) I did not try.
