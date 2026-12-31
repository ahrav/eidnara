OUTSIDE use: result table, part 4 (a session with no drop, and the walks again at the default branch's tip of 23:51 UTC)

## What I need

Nothing. This is an outside seat's result table for the lead. Parts 1 and 2 are `OUTSIDE-use-table-1` and `OUTSIDE-use-table-2`; part 3 is the prototype's, `OUTSIDE-use-prototype-answer-not-dropped`.

## What I have

Seat h378 (use, usability; O5.3); x86_64; the provider and the person's means as in part 1.

### A session in which the agent calls no `eidnara_reduce` (`walk/walk-b.ts` with `H378_MODE=reduce H378_NODROP=1 H378_FILLERS=16`; `records/walk-b-nodrop`; the build of `7230f25668`; one run)

The README of the tip says of Eidnara without the agent's drops: "It still makes its own cuts of old tool output." So the control: the session of walk B, sixteen turns under the same pressure, and no call of the tool.

| request | `wallaby-1013`, the typed answer | where it stands |
|---|---|---|
| turns 1 to 15 | 1 | in the `question` tool's result, `§12§ User has answered your questions: [...]` (read at turns 8 and 12) |
| turn 16 | 1 | in `<session-history>`: a fold took its turn; the line is the campaign's summarizer script's copy of `TC: question; completed; bytes=175; output="[...]"` |

`/eidnara-status` at the end: `Pending: 0 drops, 55 tags`; passes: `HARD coverage_fold ×2, HARD pressure_refold ×3`. So in this run Eidnara's own cuts did not take the answer: it left the request only with the fold of its turn. Case 1 of part 2 is the agent's drop, and case 3 the fold's transcript.

### The walks again at the default branch's tip of 23:51 UTC (`origin/main` at `f33db02f65648f12846cb86cc0eedf018649dc23`; `walk/build-tip2.sh`, the README's Install steps again; payload manifest `cf127900febd...`; one run each)

Between `7230f25668` and `f33db02f65`, `git diff --stat` names 17 files; of the files that the findings name, only `README.md` (6 lines, on `eidnara_reduce` in Pi) is among them, and `crates/daemon/src/transform.rs`, `crates/daemon/src/history_summarizer_chunk.rs`, `packages/opencode-plugin/src/shared/memory-capture.ts` and `packages/opencode-plugin/src/tools/eidnara-reduce/` are not.

| walk | what it showed at `7230f25668` | at `f33db02f65` | records |
|---|---|---|---|
| A | 8 of 8 typed answers and the comment in the list and the next block; the chosen label and the printed line 0, 0, 0; the four leaning answers alone in the block | the same twelve rows, figure for figure | `tip2-walk-a` |
| B, reduce | the typed answer 0 from turn 6 with `[dropped §12§]`; the typed message 1 throughout | the same | `tip2-walk-b-reduce` |
| B, fold | `U:` for the typed message; `A:` and `TC:` for the typed answer and for both printed lines | the same four lines | `tip2-walk-b-fold` |
| D | the refusal's line: 0 in the requests of the reader of memory, 0 in the list, 0 in the next block | the same | `tip2-walk-d` |
| G, fourteen turns | the comment 1 until its fold; the answer 0 from turn 7; the refusal's line 0 from turn 9 | the same | `tip2-walk-g-long` |

So the four findings stand at the tip of 23:51 as they stood at the build of 22:25. The README's new lines there name a way round case 1 that I did not run: with `eidnara_reduce` turned off at the harness the agent cannot drop ("OpenCode has no such switch" is said there of the tags, which stay; `"tools": {"eidnara_reduce": false}` is the form that the README's configuration table gives for `eidnara_memory`).

### Walk J: the person answers and then stops the agent (`walk/walk-j.ts`; `records/walk-j`, `walk-j-control`; the build of `7230f25668`; one run each)

The person types `Always rebase onto the wallaby-1013 branch first.` into the answer box and presses stop (`POST /session/<id>/abort`, status 200) while the model's answer to it is on its way; OpenCode's message behind the answer then has the error `MessageAbortedError` and no part. The control is a rule typed as a message whose turn is stopped in the same way.

| the person's line | request of the next turn | list | block of the next session | verdict |
|---|---|---|---|---|
| typed into the answer box, the turn stopped behind the answer | 1 | 1 | 1 | holds: memory reads the answer of a stopped turn |
| typed as a message, its turn stopped (control) | 1 | 1 | 1 | holds |

### A row of part 1 set right: the notice of a correction (`records/walk-e-log`, one run with the plugin's log kept)

Part 1 says of walk E that no notice came behind the correction typed into the answer box, and calls it not established. The plugin's log of that session has the notice: `Memory replaced this rule with what you said: mem_cf41ab934bbaefd82cc0a8a7ccffe54d`. In `opencode serve` with no terminal it is shown nowhere else, which is what the README says of a session that no terminal shows. So the README's sentence "The session says behind the turn which rule it replaced" holds for a correction typed into the answer box as far as a rig without a terminal can see.

### The way back with `source_capture.enabled` on (`walk/walk-a.ts` with `H378_SOURCES=1`; `records/walk-a-sources`; one run)

The README says that `source_capture.enabled` "stores the text of your messages, the results of tools and the project documents for later lookups". With it on, `/eidnara-memory-mark show` for the leaning answer c9 prints the same lines as in part 1 (`message: opencode-question-answer#prt_2c96b07f80013YM2ZvJl6W3OwC#0#0`, `quoted sentence: "Nightly, but only the koala-1010 build of it"`) and no question. The agent's search answer changes in one place: `"citation":"cited","citation_blocks":[0],"citation_evidence":["srcev:ecacc36dabbf..."]` where it had `"citation":"source_capture_off"`. The README names neither `srcev` nor `citation_evidence` (0 occurrences), so the setting gives the person no further step back to the question. The finding `OUTSIDE-use-answer-without-its-question` stands with the setting on.

### Counts over the whole seat

Runs of a walk: 43. 33 have a record directory of their own (26 on the build of `7230f25668`, 2 on the prototype's install, 5 at `f33db02f65`). Of the other 10, a later run of the same name replaced the records: 7 were trials of the rig (2 of walk A with faults of the seat's own script, in how it read the block and in the quoting of the line that a program prints; 4 with turns so short that no pass rewrote the request within eight turns, so the drop stayed queued; 1 of the fold with the same quoting fault) and 3 were whole runs ahead of an added cell. The typed answer under the agent's drop: dropped in 9 of 9 runs on the two unchanged builds in which a pass rewrote the request behind the call, and in 0 of 2 on the prototype. The typed answer in a fold's transcript: an `A:`/`TC:` line in every fold that held one. The refusal's line: read for memory in 0 of 3 runs; dropped in 3 of 3 runs of fourteen turns (one of them on the prototype, which does not cover it). Text that nobody typed, kept as the user's by memory: 0 of 3 cells (an agent's label, a printed line, a printed line described "question"), in every run that held the cell.
