OUTSIDE explore: the table of window change by sink, Pi, the default branch's tip

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet, part 1 of 3 (Pi at the tip; part 2 is OpenCode at the tip, part 3 the prototype).

## What I have

Seat h298, host x86_64, 96 cores. Build: the default branch's tip `a611e993f`, the direct-host fixture in release profile (SHA-256 of the binary `016b6f02…f592`), Pi 1.10.0 as the repository pins it, the Pi plugin's build of the same tree, a scripted model. 108 cells, one data root each, fourteen at a time, about three minutes: `outside/h298/rig/batch.sh pi <scratch> <out> 14 cells-pi-all.txt`, then `bun outside/h298/rig/compact.ts <out> pi`. Every cell ran to its end (0 failed).

**A cell.** Fifty results of the listed tool `probe` (ten a turn; each result holds four made-up words: `w` that nothing repeats, `a` that the turn's answer repeats, `q` that a later answer quotes, `m` of which five go into a memory that the model writes), ten results of the unlisted tool `plain` (`u`), one `bash` command, listed too, that prints a line (`f`) and fails. Then the window changes of the row, each between the results and what follows them. Then the quoting answer, the memory, and ten long turns until Eidnara folds. Then every file below the cell's directory and every cell of every table of every SQLite file is read for each mark, for the SHA-256 of each result's text, and for sentinel marks as UTF-16, hex and base64.

**The window changes.** `fold`: long turns until Eidnara's fold. `overflow`: the provider refuses a request as too long and Pi compacts by itself, its summary by a model that repeats every made-up word it is shown (in the row `overflow`, 40 of the 50 results stand ahead of Pi's cut). `compact`: the person's `/compact`, which never ran Pi's own summary: in 19 of its 21 rows the plugin cancelled it ("Compaction cancelled"), behind a fold Pi answered "Already compacted" and behind its own compaction "Nothing to compact (session too small)"; those rows read as the rows without it. `resume`: the daemon ended and started, Pi started on the session file. `fork`: Pi's `clone`. `tree`: back to the line of the probes 21 to 30 in the tree, no summary, and another line. `edit`: Pi's `fork` before that line, and another line. `off`, `on`: `"transient_tools": []` and the list again, Pi started on the session behind each. `bad`, `good`: `"transient_tools": "probe"` (no array, so every tool's result is transient) with ten more results of `plain` made under it (`v`), and the list again.

**The columns.** rows: `tags.source_bytes`. summaries: `history_segments.content`, `.p1`, `.p2`. sources: `kernel/artifacts/objects/*` (text) with `evidence_meta.artifact_digest` and `observations.observation_payload` (SHA-256). T<n>: the own bytes of n of the 51 listed results (50 `w`, 1 `f`) found as text; D<n>: found as the SHA-256 of the result's text; a dot: neither. identities: the tool results of `block_identities` under the fixed word `transient` / under a digest of their bytes (51 / 11 where nothing changed: 50 probes and the command under the word; ten `plain` results and the memory tool's under a digest; a fork doubles them). summarizer shown: how many listed results the History Summarizer's requests held in full. u, v: how many of the ten results of the unlisted tool stand as text in rows / summaries / sources.

**What is not in the table because it is the same in every row.** The capture queue (`memory_capture_jobs.text`), the memory (`decisions.decision_payload`), every other table, the logs and every other file of Eidnara's hold none of the 51 in any of the 107 rows of the list's arm, in any form. The repeated words are kept as the README says, as far as the window still shows them: `a` and `q` in rows, summaries and the capture queue, `m` in the memory. The harness's own session files hold all 51 in every row. With no list (the first row) the scan finds all 51 in rows, summaries and sources, and the failed command as a fact in `decisions`.

**The counts.** Of 107 window changes by 3 sinks, 80 cells in 41 window changes hold a listed tool's own bytes: 41 cells in 22 changes that hold `off` and no summary of Pi's own, 30 in 16 that hold Pi's own summary and no `off`, 9 in 3 that hold both, and 0 in the other 66: the 64 changes that hold neither, and `fold + off` and `fold + overflow`, where Eidnara had folded the results first. Something that the person did not list and that is not there at the end of a sequence whose list is repaired (the eight rows `bad + … + good`, six slots a row): 18 of 48 slots under ten, 10 of 36 without the two rows whose step back or edit takes the results out of the window. The 88 cells that ran twice (from 00:28 and from 00:49 UTC) agree line for line in these columns.

| window change | rows | summaries | sources | identities word/digest | summarizer shown | u rows/sum/src | v rows/sum/src |
|---|---|---|---|---|---|---|---|
| (no list) none | T51 | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| none | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| overflow | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| compact | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| tree | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| edit | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| off | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| off + on | . | . | T32 D32 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| fold + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + overflow | . | . | . | 0/1 | . | 10/0/10 | 0/0/0 |
| fold + compact | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + fork | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + tree | . | . | . | 20/1 | . | 10/0/10 | 0/0/0 |
| fold + edit | . | . | . | 71/11 | . | 10/10/10 | 0/0/0 |
| fold + off | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| fold + bad | . | . | . | 62/10 | . | 10/10/10 | 0/0/0 |
| overflow + fold | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| overflow + overflow | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| overflow + compact | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| overflow + resume | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| overflow + fork | T40 | T40 | . | 52/21 | w40 | 10/10/10 | 0/0/0 |
| overflow + tree | T40 | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| overflow + edit | T40 | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| overflow + off | T40 | T41 | T1 | 50/12 | w40 f1 | 10/10/10 | 0/0/0 |
| overflow + bad | T40 | T40 | . | 72/0 | w40 | 10/0/10 | 0/0/0 |
| compact + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| compact + overflow | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| compact + compact | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| compact + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| compact + fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| compact + tree | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| compact + edit | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| compact + off | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| compact + bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| resume + fold | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + overflow | T40 | T40 | . | 51/11 | w40 | 10/10/10 | 0/0/0 |
| resume + compact | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + resume | . | . | . | 51/11 | . | 10/10/10 | 0/0/0 |
| resume + fork | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| resume + tree | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| resume + edit | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| resume + off | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| resume + bad | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| fork + fold | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + overflow | T40 | T40 | . | 102/21 | w40 | 10/10/10 | 0/0/0 |
| fork + compact | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + resume | . | . | . | 102/21 | . | 10/10/10 | 0/0/0 |
| fork + fork | . | . | . | 153/31 | . | 10/10/10 | 0/0/0 |
| fork + tree | . | . | . | 102/21 | . | 10/0/10 | 0/0/0 |
| fork + edit | . | . | . | 122/21 | . | 10/0/10 | 0/0/0 |
| fork + off | . | T51 | T51 D50 | 51/72 | w50 f1 | 10/10/10 | 0/0/0 |
| fork + bad | . | . | . | 123/10 | . | 10/0/10 | 0/0/0 |
| tree + fold | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| tree + overflow | T10 | T10 | . | 51/11 | w10 | 10/0/10 | 0/0/0 |
| tree + compact | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| tree + resume | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| tree + fork | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| tree + tree | . | . | . | 51/11 | . | 10/0/10 | 0/0/0 |
| tree + edit | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| tree + off | . | T20 | T20 D20 | 31/31 | w20 | 10/0/10 | 0/0/0 |
| tree + bad | . | . | . | 62/10 | . | 10/0/10 | 0/0/0 |
| edit + fold | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| edit + overflow | T10 | T10 | . | 71/11 | w10 | 10/0/10 | 0/0/0 |
| edit + compact | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| edit + resume | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| edit + fork | . | . | . | 91/11 | . | 10/0/10 | 0/0/0 |
| edit + tree | . | . | . | 71/11 | . | 10/0/10 | 0/0/0 |
| edit + edit | . | . | . | 91/11 | . | 10/0/10 | 0/0/0 |
| edit + off | . | T20 | T20 D20 | 51/31 | w20 | 10/0/10 | 0/0/0 |
| edit + bad | . | . | . | 82/10 | . | 10/0/10 | 0/0/0 |
| off + fold | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + overflow | T40 | T41 | T51 D50 | 0/62 | w40 f1 | 10/10/10 | 0/0/0 |
| off + compact | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + resume | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + fork | T51 | T51 | T51 D50 | 0/123 | w50 f1 | 10/10/10 | 0/0/0 |
| off + tree | . | T20 | T32 D32 | 0/62 | w20 | 10/0/10 | 0/0/0 |
| off + edit | T20 | T20 | T32 D32 | 0/82 | w20 | 10/0/10 | 0/0/0 |
| off + off | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| off + bad | . | . | T32 D32 | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + fold | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + overflow | T50 | T50 | . | 72/0 | w50 | 10/0/10 | 0/0/0 |
| bad + compact | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + resume | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + fork | . | . | . | 143/0 | . | 10/0/10 | 0/0/0 |
| bad + tree | . | . | . | 72/0 | . | 10/0/10 | 0/0/0 |
| bad + edit | . | . | . | 92/0 | . | 10/0/10 | 0/0/0 |
| bad + off | . | T51 | T51 D50 | 0/72 | w50 f1 | 10/10/10 | 0/10/10 |
| bad + bad | . | . | . | 82/0 | . | 10/0/10 | 0/0/0 |
| off + fold + on | . | T51 | T51 D50 | 0/62 | w50 f1 | 10/10/10 | 0/0/0 |
| bad + fold + good | . | . | . | 71/1 | . | 10/0/10 | 0/0/0 |
| off + overflow + on | T40 | T40 | T51 D50 | 1/61 | w40 | 10/10/10 | 0/0/0 |
| bad + overflow + good | T50 | T50 | . | 61/11 | w50 | 10/0/10 | 0/10/10 |
| off + compact + on | . | . | T51 D50 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + compact + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| off + resume + on | . | . | T32 D32 | 51/11 | . | 10/10/10 | 0/0/0 |
| bad + resume + good | . | . | . | 51/21 | . | 10/10/10 | 0/10/10 |
| off + fork + on | T51 | . | T32 D32 | 51/72 | . | 10/10/10 | 0/0/0 |
| bad + fork + good | . | . | . | 122/21 | . | 10/10/10 | 0/10/10 |
| off + tree + on | . | . | T32 D32 | 20/42 | . | 10/0/10 | 0/0/0 |
| bad + tree + good | . | . | . | 71/1 | . | 10/0/10 | 0/0/0 |
| off + edit + on | T20 | . | T32 D32 | 20/62 | . | 10/0/10 | 0/0/0 |
| bad + edit + good | . | . | . | 91/1 | . | 10/0/10 | 0/0/0 |
