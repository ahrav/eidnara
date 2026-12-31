OUTSIDE use: table 1, the no that was written wrong, by slip and harness, in counts

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h434 (use, usability; O5.2), host x86_64, 31 December 2026; the default branch built at `9946d526c0a1c9690313d61874b846111ec8eff5` by the README's Install block and installed as the README says; Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model. 88 cells, each a person with a data root, a configuration home and a repository of their own: 44 slips and controls, each in Pi and in OpenCode. Rig and records: branch `eid-outside/eid-1/outside-h434-usability`, `outside/h434/` (`rig/slip.ts` with the list of slips, `rig/lane-slip.sh`, `out/<cell>.json`, `out/rows.json`, `rig/tableslip.ts` which prints this table).

**A cell.** The README's steps for the harness (for Pi `pi install`, `eidnara doctor --harness pi --force`; `eidnara setup --harness <harness>` at a terminal with a summarizer model chosen), then the person's one line in the file that setup wrote, with its slip; in OpenCode, where the README's row asks for it (`compaction.enabled`, `history_summarizer.disable`), setup run again; `eidnara doctor --harness <harness>`; then a scripted hour of four sessions: two typed rules, one `eidnara_memory` write and two `eidnara_search` calls; a later session with a question; a long session (a tool's output of 30 KB, the mark on it, turns of 40 KB until a summary stands in a request, twelve at most, then a correction of the first rule); a last session with the question, a revision by the tool and two searches. `/eidnara-status` in each session. One cell: `bash rig/lane-slip.sh <lane> <port> <cell>`.

**The columns.** "took": did the capability that the person wrote off stop, by the scripted model's request log: for capture 0 extraction requests; for the block 0 bytes of `<project-memory>` in the first request of the second and the fourth session; for summaries and the edit 0 summarizer requests and no `eidnara_reduce` among the tools; for the summarizer 0 summarizer and 0 extraction requests; the hint is "not shown by a run", since no request of the walk held a hint (0 bytes in 88 cells), with the switch on as with it off. "went beside it": what the right form of the same no leaves on and this cell lost. "Eidnara tools offered": of `eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, in the first session. "Pi: notices of the file": distinct notices at the starts of the four sessions that name the configuration (the notice of the first request before the daemon is up is not counted). The doctor's three figures are its own summary line behind the slip. The two harnesses agree in "took" and in "went beside it" in 44 of 44 rows, so each stands once. A row `-r2` is a repeat on fresh roots. A row `-fix` is the slip mended behind the first session (the quotes taken away), so its block and its requests are those behind the mend, and its doctor's figures those before it.

| slip | what the person wrote | wants off | took (Pi / OpenCode where they part) | extraction requests Pi / OpenCode | summaries Pi / OpenCode | block bytes in the 2nd, 4th session | Eidnara tools offered | went beside it | Pi: notices of the file in 4 starts | doctor PASS/WARN/FAIL, Pi | doctor, OpenCode |
|---|---|---|---|---|---|---|---|---|---|---|---|
| none | `(nothing)` | nothing | - | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| ok-cap | `memory: "auto_capture": false` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-cap-str | `memory: "auto_capture": "false"` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| t-cap-num | `memory: "auto_capture": 0` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| o-cap | `memory: "auto_capture": { "enabled": false }` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| d-cap-first | `"memory": { "auto_capture": false } (a second block, ahead of setup's)` | capture | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| d-cap-last | `"memory": { "auto_capture": false } (a second block, behind setup's)` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-json | `eidnara.json beside setup's eidnara.jsonc: { "memory": { "auto_capture": false } }` | capture | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| f-proj-cap | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_capture": false } }` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 9/0/0 | 12/0/0 |
| s-comma | `memory: "auto_capture": false with no comma behind it` | capture | memory off whole | 0 / 0 | 0 / 0 | 0, 0 | 3 | summaries, the edit, explicit memory, search of stored memories | 2 | 6/4/1 | 7/5/2 |
| s-bom | `memory: "auto_capture": false, the file saved with a byte order mark` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| s-word | `memory: "auto_capture": False` | capture | memory off whole | 0 / 0 | 0 / 0 | 0, 0 | 3 | summaries, the edit, explicit memory, search of stored memories | 2 | 6/4/1 | 7/5/2 |
| ok-inj | `memory: "auto_inject": { "enabled": false }` | the block | yes | 25 / 29 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-inj-str | `memory: "auto_inject": { "enabled": "false" }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-inj-str-r2 | `memory: "auto_inject": { "enabled": "false" }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-inj-num | `memory: "auto_inject": { "enabled": 0 }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| o-inj | `memory: "auto_inject": false` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| o-inj-r2 | `memory: "auto_inject": false` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| u-inj | `memory: "auto_inject": { "enable": false }` | the block | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| d-inj-first | `"memory": { "auto_inject": { "enabled": false } } (a second block, ahead of setup's)` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-proj-inj | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_inject": { "enabled": false } } }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| ok-hint | `memory: "auto_search": { "enabled": false }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-hint-str | `memory: "auto_search": { "enabled": "false" }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| o-hint | `memory: "auto_search": false` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| u-hint | `memory: "auto_search": { "enable": false }` | the hint | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| f-proj-hint | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_search": { "enabled": false } } }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 9/0/0 | 12/0/0 |
| ok-win | `"compaction": { "enabled": false }` | summaries and the edit | yes | 29 / 31 | 0 / 0 | 586, 693 | 3 | - | 0 | 8/0/0 | 10/0/0 |
| ok-win-r2 | `"compaction": { "enabled": false }` | summaries and the edit | yes | 29 / 32 | 0 / 0 | 586, 693 | 3 | - | 0 | 8/0/0 | 10/0/0 |
| t-win-str | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| t-win-str-r2 | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| t-win-num | `"compaction": { "enabled": 0 }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| o-win | `"compaction": false` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| p-win | `"compaction": { "disable": true }` | summaries and the edit | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| f-proj-win | `.eidnara/eidnara.jsonc of the project: { "compaction": { "enabled": false } }` | summaries and the edit | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| ok-sum | `history_summarizer: "disable": true` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 8/0/0 | 10/0/0 |
| t-sum-str | `history_summarizer: "disable": "true"` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| t-sum-num | `history_summarizer: "disable": 1` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| o-sum | `"history_summarizer": false (in the place of setup's block)` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| p-sum | `history_summarizer: "enabled": false` | the summarizer (summaries, capture) | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| d-sum-first | `"history_summarizer": { "disable": true } (a second block, ahead of setup's)` | the summarizer (summaries, capture) | NO | 25 / 28 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-proj-sum | `.eidnara/eidnara.jsonc of the project: { "history_summarizer": { "disable": true } }` | the summarizer (summaries, capture) | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| none-r2 | `(nothing)` | nothing | - | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-inj-str-fix | `memory: "auto_inject": { "enabled": "false" }` | the block | yes | 25 / 29 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-win-str-fix | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 24 / 26 | 0 / 0 | 586, 693 | 3 | - | 1 | 7/2/0 | 8/3/1 |

**Reading of the table.**

- Of the 31 slips (the table's 44 rows without the control and the five right forms `ok-*`, the five repeats `-r2` and the two mended cells `-fix`), the no took alone in 9 (`t-cap-str`, `t-cap-num`, `o-cap`, `d-cap-last`, `f-proj-cap`, `s-bom`, `t-sum-str`, `t-sum-num`, `o-sum`), took and cost another capability in 9 (`t-win-str`, `t-win-num`, `o-win`: capture; `s-comma`, `s-word`: memory whole; `p-sum`, `p-win`, `u-inj`, `u-hint`: all of Eidnara), did not take in 10 (`t-inj-str`, `t-inj-num`, `o-inj`, `d-cap-first`, `d-inj-first`, `d-sum-first`, `f-json`, `f-proj-inj`, `f-proj-win`, `f-proj-sum`), and is not shown by a run in the 3 of the hint (`t-hint-str`, `o-hint`, `f-proj-hint`; by the daemon's code, `SWITCHES_OFF_IN_ANY_FORM` in `crates/daemon/src/config.rs`, the first two count as off, and a project's file may turn the hint off).
- The capability on which a slip of type or shape is taken for a yes is the block alone (`OUTSIDE-use-block-no-misread-as-yes`). On capture, the summarizer and the window the same slips take; on the window they rest capture too (`OUTSIDE-use-window-no-slip-rests-capture`).
- A right no in a place that is not read for it runs as a yes with a doctor's WARN, and for an `eidnara.json` beside the `eidnara.jsonc` with no word at all (`OUTSIDE-use-no-in-an-unread-place`).
- A Pi session names the file at its start in each of the 14 rows in which the file is refused or unresolved, and in the right form of the summarizer's no (`ok-sum`, whose notice says what the no does and how to take it back); it names it in none of the 18 rows in which the file is admitted and the doctor has a WARN.
- The doctor's verdict for one file parts by harness in 6 slips: `t-win-str`, `t-win-num`, `o-win`, `t-sum-str`, `t-sum-num`, `o-sum` are WARN alone for Pi ("Nothing failed") and hold a FAIL for OpenCode.
- The same build against itself: the five repeats (`none`, `ok-win`, `t-inj-str`, `o-inj`, `t-win-str`, each in both harnesses, 10 pairs of cells) give the same figure in every column, but for one extraction request in OpenCode's `ok-win` (31 and 32) and 12 bytes of the waiting queue in `t-win-str`.

**Limits.** A scripted model: the records show what the product does with what a model answers. Pi in its RPC mode and OpenCode through `opencode serve`: no terminal of either was seen, so OpenCode's toast and dialog at a terminal's start are not in the table; by the code (`showConfigWarningsOnMount`, `packages/opencode-plugin/src/tui/index.tsx`) its terminal lists the first five warnings of a configuration in a toast. One hour a cell; no time was measured. The slips are one person's guess at ordinary ones; a misspelled key name was left to the tickets but for the four rows `p-*` and `u-*`. The hint cannot be shown either way.
