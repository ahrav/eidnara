OUTSIDE use: the table of the named person's story (O5.5), part 1 of 2

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h386 (use, usability), statement O5.5, host x86_64, 00:10 to 00:46 UTC on 31 December 2026. Build: the default branch's tip `f33db02f65648f12846cb86cc0eedf018649dc23`; `eidnara-host` and the example `resumed_task` built by the five lines in the header of `packages/e2e-tests/scripts/typed-walk.ts`; Pi and OpenCode 1.19.6 as that walk pins them; the walk's scripted model and fixture daemon. Instrument: `packages/e2e-tests/scripts/h386-named-walk.ts` on the branch `eid-outside/eid-1/outside-h386-usability`. Records: `outside/h386/runs/run1` to `run6` on that branch and `~/research/outside/h386/`, one JSON file a cell run; `summary.txt` beside them is this table as `jq -r -f summary.jq` reads it from the records.

**The walk of one cell.** A decision ("Name every temporary file with the prefix zq17.") is typed in the first harness and read for memory. The host's task is begun twice, each with a state file of its own: `n` without `--principal`, `p` with `--principal alice`, and stopped at its half-way line. The daemon is restarted. The second harness is opened and asked ("What is left to do here?"), then corrected ("... the prefix kw83."). The daemon is restarted. The first harness is opened and asked. Then every reader is read: the tool mode bound as the README's launches are (version 1, principal `walker`) and as the README tells a named person to bind (versions 1 and 2, principal `alice`), and each state file of the task started again without the name and with it. About 12 s a cell, 25 s with a cure.

**A cell** is a schedule of the name, an order (Pi first or OpenCode first) and a place (a checkout's root or a folder with no repository). The schedule has a letter for each of the three sessions: `a` where the harness's user file names alice, `n` where it names nobody, `s` where the harness ran while the name was written and was not started anew, `r` the same with a restart of the daemon behind the writing. Both orders and both places read the same in every schedule, so a row is a schedule. 104 cell runs, 101 with readings.

**What stands in the cells.** D: the decision whole and no word of the correction. C: the correction whole and no word of the decision. D+C: both whole. The task's cell is what it printed and the word it was told, or its status and its own lines.

### Table 1: the story as it stands, with no cure

| Schedule (the name at the decision, the correction, the first harness again) | Cell runs | Second harness's first block | First harness's block behind the correction | Tool mode, version 1 | Tool mode as alice, versions 1 and 2 | Task begun `n` | Task `n`, again `n` / again `p` | Task `p`, again `n` | Task `p`, again `p` | The statement |
|---|---|---|---|---|---|---|---|---|---|---|
| `nnn` no name | 6 | D | C | C | C | half way | C, `changed` / C, `changed` | C, `changed` | C, `changed` | met |
| `nna` name set behind the correction | 9 | D | C | C | C | half way | C, `changed` / C, `changed` | C, `changed` | C, `changed` | met |
| `aaa` name ahead of the decision | 10 | D | C | nothing | C | status 1: `the Find named no result` | no state | status 1: `the record is gone or marked outdated; finding again` / `the Find named no result` | C, `changed` | met for the task that names alice at both starts, and for no other |
| `aan` name taken out behind the correction | 5 | D | nothing | nothing | C | status 1: `the Find named no result` | no state | status 1, as in `aaa` | C, `changed` | met for that task; the first harness is given neither value |
| `naa` name set between the decision and the correction | 18 | D | D+C | D | D+C | half way | D, `content` / D, `content` | D, `content` | D, `content` | not met: 72 of 72 starts print the old decision |
| `nan` the second harness alone has the name | 10 | D | D | D | D+C | half way | D, `content` / D, `content` | D, `content` | D, `content` | not met |
| `nas` as `nan`, the first harness ran while the name was written | 7 | D | D | D | D+C | half way | D, `content` / D, `content` | D, `content` | D, `content` | not met |
| `nar` as `nas`, with a restart of the daemon behind the writing | 8 | D | D (6), nothing (2, see below) | D | D+C | half way | D, `content` / D, `content` | D, `content` | D, `content` | not met |
| `ann` name taken out between the decision and the correction | 5 | nothing | C | C | D+C | status 1: `the Find named no result` | no state | C, `missing` | D, `content` | not met: not retrieved; the named task prints the old decision |
| `ana` the second harness alone lacks the name | 10 | nothing | D+C | C | D+C | status 1: `the Find named no result` | no state | C, `missing` | D, `content` | not met, as `ann` |
| `asa` as `ana`, the second harness ran while the name was written | 7 | nothing | D+C | C | D+C | status 1: `the Find named no result` | no state | C, `missing` | D, `content` | not met |
| `ara` as `asa`, with a restart of the daemon behind the writing | 6 | nothing | D+C | C | D+C | status 1: `the Find named no result` | no state | C, `missing` | D, `content` | not met |

The statement is met in 30 of 101 cell runs (`nnn`, `nna`, `aaa`, `aan`) and not met in 71. In every schedule in which the decision and the correction were typed under two names, one of them none (`naa`, `nan`, `nas`, `nar`, `ann`, `ana`, `asa`, `ara`), the correction is stored beside the decision and the decision's key keeps its text: 71 of 71. In these the task that keeps to the header of `resumed_task.rs` (the same principal at both starts) prints the old decision, told `content`, in 71 of 71.

In the first four of those schedules the second harness is given the decision and the person corrects it; in the last four the second harness is given nothing, so what she types there is to her a correction and to the product a first statement.

**The three cell runs with no reading, and the two with a reading of their own.** `ara:OpenCode:root` and `ara:OpenCode:bare` in run5 typed the correction into Pi within a second of the daemon's restart; Pi said "Eidnara's daemon is not up yet: it is still starting. Memory is off in this session until then.", the correction was never read for memory, and the cell ended at its wait of 180 s. With the instrument waiting for Pi's status to name a name (run6) both cells read as the table says. `asa:Pi:bare` in run5 ended at its wait for the session's two turns to be read (`the session's two turns read did not happen within 180000ms`); the same cell read whole in run4 and run6, and I did not look for the cause. The two `nar` runs with "nothing" are Pi first in run5: Pi's request went out a second behind the restart and Pi said "This request went out without the project's memory: Eidnara's daemon is not up yet." Four further runs (`naa` and `ana`, Pi first, run2) hold every reading of table 1 and then an error of the instrument's own, which waited for a notice that Pi's RPC mode does not send behind `mark_stale ... --yes`.

### Table 2: behind a cure

| Schedule and cure | Cell runs | First harness's next block | Tool mode, version 1 | Tool mode as alice | Task `n`, again `n` | Task `n`, again `p` | Task `p`, again `n` | Task `p`, again `p` |
|---|---|---|---|---|---|---|---|---|
| `naa`, the README's cure: `/eidnara-memory-mark mark_stale <id of the old rule>` in the first harness | 8 | C | D, labelled `outdated` | C, and D labelled `outdated` | status 1: `the record is gone or marked outdated; finding again` / `only a record marked `outdated` is left; no result` | C, `content` | status 1, the same two lines | C, `content` |
| `naa`, the correction typed once more in the first harness with the name taken out | 4 | C | C | C | C, `changed` | C, `changed` | C, `changed` | C, `changed` |
| `nan`, the correction typed once more in the first harness (which has no name) | 4 | C | C | C | C, `changed` | C, `changed` | C, `changed` | C, `changed` |
| `ana`, `asa`, `ara`, the README's cure in the first harness (the old rule is hers there) | 21 | C | C | C, and D labelled `outdated` | no state | no state | C, `missing` | C, `content` |

Behind the README's cure in `naa` a task that does not name alice has no result, and no task is told `changed`. The cure that brings every reader to the correction with `changed` is the correction said again where no name is read.
