OUTSIDE explore: the three prototypes of the driver held to the repository's own scripted comparison: 12 of its 13 tests pass, the one that fails names the old reading; with the three kept files 85 of the report's 96 cells come back

## What I need

Nothing. This is an outside seat's finding for the lead. It closes two limits that I named in `OUTSIDE-explore-retrieval-has-a-reading.md`, `OUTSIDE-explore-search-results-are-selected.md` and `OUTSIDE-explore-kept-books-prototype.md`: the end-to-end test was not run with the changes, and the count with the kept files was of two files.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system` with the three prototypes in `packages/e2e-tests/src/ab-eval/compare.ts` (`df9bc61a3`, `3edee8809`, `4dd04c36f`).

**The repository's end-to-end test with the three prototypes.**

```
$ cd packages/e2e-tests && PATH=/opt/node/line-24/bin:$PATH bun test tests/compare-scripted.test.ts
...
(fail) a scripted comparison of memory means in OpenCode > answers with the corrected value where a fact was stated and corrected in an earlier session
 649 |             expect(eidnara?.stages.retrieval).toHaveProperty("unseen");
 error: expect(received).toHaveProperty(path)   Expected path: "unseen"   Unable to find property
...
 1 skip
 1 fail
 282 expect() calls
Ran 14 tests across 1 file. [266.42s]
```

Twelve tests pass, among them the scores "as worked out ahead of the run", the cell's agreement, the arm with memory turned off, the turn stopped at its deadline, and that no process is left. The one that fails does so at the one line that states the reading the third prototype replaces; the skipped one is the prerequisites' test, which skips where the suite runs. A ticket that takes the third prototype changes that line to what the stage now holds (the statements that memory serves to a block, and the search's results). The log stands in `outside/h309-second-accountant/run-r8/tables/`.

I then made that change on my branch (commit `63ffa2e75`: the line expects the statements that memory serves to a block, and the document's paragraph on the stages says what retrieval and selection hold under Eidnara) and ran the test again: 13 pass, 1 skip, 0 fail, 309 `expect()` calls, 263 s.

**The count with all three kept files.** The prototypes leave three files under `results/<arm>/`: `calls.jsonl`, `readings.jsonl` and `captures.jsonl` (the read behind capture as it came, each statement with `visible` or `labeled`). A whole run of my workflow with them (`run-r10`, 04:57 UTC on 30 December, 225 s, 151 calls at the model's boundary), made again from the run's own files alone (`from-opencode-db.ts --books`) and scored by the second accountant:

| the report's 96 cells from the run's own files | equal | not computable |
| --- | --- | --- |
| as a run is today (OpenCode's store and the keyed log) | 75 | 21: `latency` 8, `index_upkeep` 4, `lost` 4, `missed_evidence` 2, `upkeep_tokens` 2, `replaced_entered` 1 |
| with `calls.jsonl` and `readings.jsonl` (`OUTSIDE-explore-kept-books-prototype.md`) | 81 | 15: `latency` 8, `lost` 4, `missed_evidence` 2, `replaced_entered` 1 |
| with `captures.jsonl` too | 85 | 11: `latency` 8 (to within 18 ms in this run), `missed_evidence` 2, `replaced_entered` 1 |

The three cells that stay need what the block held in the request, which no file of the run holds; a ledger of the requests gives them. Of the 13 cells with no raw record, the three files give back 10.

**The same build against itself, once more.** The whole workflow has now been lived five times with OpenCode on this build (02:58, 04:01, 04:32, 04:52 and 04:57 UTC; the first at the tip's driver, the others with one or three prototypes): the four quality scores, `lost`, `replaced_entered`, `calls` and `upkeep_tokens` are equal figure for figure in all five, and the second accountant equals the scorer in each (193 figures, none different). `tokens` is equal in the four runs whose directory has a name of two characters and stands 5 to 13 tokens higher (of 111,263 to 241,738) in the fifth, whose directory's name is one character longer: the path stands in every request, and the scripted model counts tokens from a request's bytes. The record's time of a task stands 5 to 30, 5 to 29, 5 to 18 and 5 to 18 ms above OpenCode's own clock in the four runs where I laid the two side by side, median 6 ms in each.

**Limits.** The end-to-end test ran once. The count of 85 is of two runs with OpenCode (04:52 and 04:57 UTC, alike); the branch keeps the second, since I did not keep the keyed log of the first.
