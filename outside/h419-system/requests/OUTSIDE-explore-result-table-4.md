OUTSIDE explore: result table, part 4: a longer generated day, the count in the scorer, the second pass at the branch's head, and the sums over all 66 runs with a switch off

## What I need

Nothing. This is the fourth and last part of an outside seat's result table for the lead. It adds to parts 1 to 3 what was run behind them, and its sums take the place of part 2's.

## What I have

Seat h419 (explore, system), for the source's statement O6.5; host, build and days as part 1 says (`OUTSIDE-explore-result-table-1`); 09:34 to 10:03 UTC on 31 December; the branch's head for the second pass is `67a35d41e2`.

**1. A longer day of the repository's own generator (G7s: `buildPair(7, "s", 16, ...)`, 42 tasks an age, three work sessions of 110 to 116 turns, which fold and outgrow the window).** 12 runs left records (`batch-7.sh`; 386 to 1,057 s each beside the others); the two runs of OpenCode with the fold off were made with both of the seat's later hooks, after a first try with `H419_HARNESS_COMPACTS` alone ended in "the arm opencode-fresh-eidnara: Error: history turn 0:43 left its script" in both (`u07oe-fol0`, `u07ot-fol0`). Every control answered 72 of 84 right. `bun outside/h419-system/ledger.ts` and `attribute.ts`, plans `u07oe`, `u07ot`, `u07pe`:

| switch off | harness, model | held alone, with others (the count) | turned (the arm) | cells that agree | tokens over the tasks | over the history turns |
|---|---|---|---|---|---|---|
| automatic capture | OpenCode, searching | 44, 14 | 34 | 74 of 84 | 4,925,389 (+22.4%) | -0.6% |
| | OpenCode, tip | 44, 14 | 44 | 84 of 84 | 2,905,539 (-2.5%) | -0.9% |
| | Pi, searching | 40, 16 | 34 | 78 of 84 | 2,908,890 (+4.5%) | -1.1% |
| history editing | OpenCode, searching | 0, 14 | 4 | 80 of 84 | 5,879,486 (+46.1%) | 71,501,890 (+23.3%) |
| | OpenCode, tip | 0, 14 | 22 | 62 of 84 | 3,620,503 (+21.5%) | 71,501,890 (+23.3%) |
| | Pi, searching | 0, 16 | 4 | 80 of 84 | 3,731,299 (+34.0%) | 54,230,361 (+22.3%) |
| the block | OpenCode, searching | 40, 18 | 2 | 46 of 84 | 5,379,952 (+33.6%) | +0.1% |
| | OpenCode, tip | 44, 14 | 44 | 84 of 84 | 2,886,945 (-3.1%) | -0.9% |
| | Pi, searching | 36, 20 | 2 | 50 of 84 | 3,447,326 (+23.8%) | -0.3% |
| the search hint | all three | 0, 0 | 0 | 84 of 84 each | +0.0% | +0.0% |

Where they part on this day, word for word for one cell of each kind: capture off under the searching model, `aged task-003: block (capture) in the control, tool:eidnara_search (fold) in the arm` (the search finds the fold's summary of the session that typed the statement; 10 cells in OpenCode, 6 in Pi); the fold off, `aged task-001: block (capture) + summary (fold) in the control, none in the arm` (the statement was typed in the session that asks, its line stood in the block that came with a fold's render, and without the fold the harness's own compaction drops it; 4 cells under the searching model in each harness, 22 under the default branch's model, which cannot search for it).

So on a long day under the scripted model of the default branch, history editing is what 22 of 72 right answers rest on, and the count names it for none of them alone.

**2. The count in the tree's own scorer** (commit `05e5e8c33a`). A row of an arm with Eidnara now states the parts of its last request as the optional member `carried`, a result of the product's search under the source that its own words name, and `eval_runner compare-score` writes the score `carried`; `compare-report` prints it. Word for word from `scores.json` and `report.md` of the run `n-ctrl-a_p` (Pi, the seat's day, 32 reads):

```
"carried":{"block":{"alone":2,"with_others":1},"hint":{"alone":0,"with_others":1},"search:write":{"alone":1,"with_others":0},"summary":{"alone":0,"with_others":2}}
| carried | block (alone 2, with_others 1), hint (alone 0, with_others 1), search:write (alone 1, with_others 0), summary (alone 0, with_others 2) |
```

`bun outside/h419-system/check-score.ts <scratch>/r` holds the scorer's count against the kit's own count from the same rows and labels: "176 arms whose rows state their parts; the scorer writes a count for 176; the scorer's count and the kit's are the same for 176."

**3. The second pass at the branch's head** (`outside/h419-system/final.sh <a second scratch directory of the first one's length>`, 99 runs, 09:48 to 10:02 UTC): the batches 1, 2, 3, 5 and 6 again, with the count read from the rows' own parts. 93 runs left records and the same 6 rows ended as in the first pass (the harness alone at 48 and 64 reads, the fold off at 48 and 64 reads, without the hooks). Of the 93, 92 are the first pass's in every answer, every count of calls and every sum of tokens; in the one other (`w07o-4mns_`) one cell of 128 differs, the input tokens of one task of the arm `eidnara_off` (62,800 in the first pass, 51,260 in the second; the same answer). The twelve plans of part 2 give the same sums in the second pass: 1,010 of 1,048 cells, with the same 38 cells apart.

**4. The sums over all 66 runs with a switch off** (parts 2 and 3 with the day G7s; `bun outside/h419-system/tally.ts <scratch>/r <the fifteen plans>`):

| switch off | runs | cells that agree | another carrier takes the place | the harness's history takes the place | turned though the count named another carrier or none | runs in which more turned than the count held alone | runs in which something turned where the count held nothing |
|---|---|---|---|---|---|---|---|
| automatic capture | 12 | 444 of 460 | 16 | 0 | 0 | 0 | 0 |
| memory writes | 5 | 60 of 60 | 0 | 0 | 0 | 0 | 0 |
| tool access | 2 | 24 of 24 | 0 | 0 | 0 | 0 | 0 |
| history editing | 18 | 494 of 532 | 0 | 3 | 35 | 7 | 3 |
| the block | 12 | 360 of 460 | 100 | 0 | 0 | 0 | 0 |
| the search hint | 17 | 518 of 520 | 2 | 0 | 0 | 0 | 0 |
| all | 66 | 1,900 of 2,056 | 118 | 3 | 35 | 7 | 3 |
| all, under the searching model | 49 | 1,354 of 1,484 | 118 | 2 | 10 | 4 | 2 |
| all, under the default branch's model | 17 | 546 of 572 | 0 | 1 | 25 | 3 | 1 |

**What the sums say.** (a) For the five switches other than history editing, in 48 of 48 runs no more answers turned than the count held alone, and nothing turned where the count held nothing: the count is an upper bound of what the capability was needed for, read from the one arm. (b) Under a model that calls no search the bound is exact for them: all 420 cells of their 12 runs agree. (c) Under a model that searches, 118 cells stayed right through a second road (a search's answer of the captured statement or of a fold's summary), so there the count says what was used and the arm what was needed. (d) For history editing neither bound holds (7 and 3 of 18 runs): the fold stands where the harness's history would stand below the window, and it feeds the block's line and the hint past it. That column needs its arm with the fold off, which in OpenCode exists only with the seat's two later hooks. Part 2's sentence that the count and the arm agree on all cells of automatic capture, memory writes and tool access holds for the days of parts 1 to 3 and not for the longer day: there 16 of the 168 cells of automatic capture under the searching model stayed right.

**Limits.** As in parts 1 to 3: the scripted model, the scripted peers of both summaries, the fixture daemon and its scan, no sandbox, tokens by the driver's estimate. The longer day is one seed in three arms, each row run once; its queries are the seat's reading of each prompt.
