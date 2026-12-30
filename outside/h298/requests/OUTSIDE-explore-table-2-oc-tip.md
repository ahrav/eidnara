OUTSIDE explore: the table of window change by sink, OpenCode, the default branch's tip

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet, part 2 of 3 (OpenCode at the tip; part 1 is Pi at the tip and holds the legend in full, part 3 the prototype).

## What I have

Seat h298, host x86_64. Build: the default branch's tip `a611e993f`, the direct-host fixture in release profile (the binary of part 1), OpenCode 1.19.6, the OpenCode plugin's build of the same tree, a scripted model. 88 cells, fourteen at a time, about five minutes: `outside/h298/rig/batch.sh oc <scratch> <out> 14 cells-oc-all.txt`, then `bun outside/h298/rig/compact.ts <out> oc`. Every cell ran to its end (0 failed).

**A cell** is the cell of part 1: fifty results of the listed tool `probe` (a tool file of the project), ten of the unlisted `plain`, one failing `bash` command, listed too; the window changes of the row; a quoting answer, a memory, a fold; the scan.

**The window changes as OpenCode has them.** `fold`: long turns until Eidnara's fold. `compact`: the person's `/compact` (`POST /session/<id>/summarize`), OpenCode's own summary by a model that repeats every made-up word it is shown; its request showed that model all 51 results. `resume`: the daemon ended and started, OpenCode's server started on the same data. `fork`: the session's fork. `tree`: an undo to the line of the probes 21 to 30 and a redo. `edit`: an undo to that line and another line in its place. `off`, `on`, `bad`, `good`: as in part 1, OpenCode's server started again behind each.

**The columns** are those of part 1. rows: `tags.source_bytes`; summaries: `history_segments`; sources: the artifact files and the SHA-256 in `evidence_meta` and `observations`; T<n> as text and D<n> as SHA-256, of 51; identities under the word / under a digest; u and v: the unlisted tool's ten results in rows / summaries / sources.

**What is not in the table because it is the same in every row.** The capture queue, the memory, every other table, the logs and every other file of Eidnara's hold none of the 51 in any of the 87 rows of the list's arm, in any form. OpenCode's own `opencode.db` holds all 51 in every row. With no list (the first row) the scan finds all 51 in rows, summaries and sources. In this rig OpenCode cannot run the extraction of memory capture (its log says "Model not found: fixture/deterministic" for the capture session), so the capture queue is filled and not worked.

**The counts.** Of 87 window changes by 3 sinks, 83 cells in 36 window changes hold a listed tool's own bytes: 34 cells in 19 changes that hold `off` and no summary of OpenCode's own, 40 in 14 that hold OpenCode's own summary and no `off`, 9 in 3 that hold both, and 0 in the other 51: the 49 changes that hold neither, and `fold + off` and `fold + compact`, where Eidnara had folded the results first. Something that the person did not list and that is not there at the end of a sequence whose list is repaired (the seven rows `bad + … + good`, six slots a row): 13 of 42 slots under ten, 8 of 30 without the rows of the undo. The 88 cells that ran twice (from 00:38 and from 00:49 UTC) agree line for line in these columns.

| window change | rows | summaries | sources | identities word/digest | summarizer shown | u rows/sum/src | v rows/sum/src |
|---|---|---|---|---|---|---|---|
| (no list) none | T51 | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| none | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| compact | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| tree | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| edit | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| off | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| off + on | . | . | T32 D32 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| fold + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + compact | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fold + tree | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + edit | . | . | . | 20/1 | . | 10/0/10 | 0/0/0 |
| fold + off | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + bad | . | . | . | 62/10 | . | 10/10/10 | 0/0/0 |
| compact + fold | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + compact | T51 | . | T51 | 51/11 | . | 10/0/10 | 0/0/0 |
| compact + resume | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + fork | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + tree | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + edit | T51 | . | T51 | 51/11 | . | 10/0/10 | 0/0/0 |
| compact + off | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + bad | T51 | T51 | T51 | 62/10 | w50 f1 | 10/10/10 | 0/0/0 |
| resume + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + compact | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| resume + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| resume + tree | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + edit | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| resume + off | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| resume + bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| fork + fold | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + compact | T51 | T51 | T51 | 102/21 | w50 f1 | 10/10/10 | 0/0/0 |
| fork + resume | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + fork | . | . | . | 153/31 | . | 10/10/10 | 0/0/0 |
| fork + tree | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + edit | . | . | . | 102/21 | . | 10/0/10 | 0/0/0 |
| fork + off | . | T51 | T51 D51 | 51/72 | w50 f1 | 10/10/10 | 0/0/0 |
| fork + bad | . | . | . | 123/10 | . | 10/0/10 | 0/0/0 |
| tree + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| tree + compact | T51 | T51 | T51 | 51/11 | w50 f1 | 10/10/10 | 0/0/0 |
| tree + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| tree + fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| tree + tree | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| tree + edit | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| tree + off | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| tree + bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| edit + fold | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| edit + compact | T20 | T20 | T20 | 51/11 | w20 | 10/0/10 | 0/0/0 |
| edit + resume | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| edit + fork | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| edit + tree | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| edit + edit | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| edit + off | . | T20 | T20 D20 | 31/31 | w20 | 10/0/10 | 0/0/0 |
| edit + bad | . | . | . | 62/10 | . | 10/0/10 | 0/0/0 |
| off + fold | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + compact | T51 | T51 | T51 D32 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + resume | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + fork | T51 | T51 | T51 D51 | 0/123 | w50 f1 | 10/10/10 | 0/0/0 |
| off + tree | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + edit | . | T20 | T32 D32 | 0/62 | w20 | 10/0/10 | 0/0/0 |
| off + off | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + bad | . | . | T32 D32 | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + fold | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + compact | T10 | T10 | T10 | 72/0 | w10 | 10/0/10 | 0/0/0 |
| bad + resume | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + fork | . | . | . | 133/0 | . | 10/0/10 | 0/0/0 |
| bad + tree | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + edit | . | . | . | 62/0 | . | 10/0/10 | 0/0/0 |
| bad + off | . | T51 | T51 D51 | 0/72 | w50 f1 | 10/10/10 | 0/10/10 |
| bad + bad | . | . | . | 82/0 | . | 10/0/10 | 0/0/0 |
| off + fold + on | . | T51 | T51 D51 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| bad + fold + good | . | . | . | 71/1 | . | 10/0/10 | 0/0/0 |
| off + compact + on | T51 | T51 | T51 D32 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| bad + compact + good | T10 | T10 | T10 | 51/21 | w10 | 10/10/10 | 0/10/10 |
| off + resume + on | . | . | T32 D32 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + resume + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| off + fork + on | T51 | . | T32 D32 | 51/72 | . | 10/10/10 | 0/0/0 |
| bad + fork + good | . | . | . | 112/21 | . | 10/10/10 | 0/10/10 |
| off + tree + on | . | . | T51 D51 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + tree + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| off + edit + on | . | . | T32 D32 | 20/42 | . | 10/0/10 | 0/0/0 |
| bad + edit + good | . | . | . | 61/1 | . | 10/0/10 | 0/0/0 |
