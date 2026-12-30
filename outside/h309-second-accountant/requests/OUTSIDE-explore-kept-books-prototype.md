OUTSIDE explore: a prototype in which a comparison arm keeps two more files gives back 6 of the 13 cells with no raw record, and a second whole run gives the same table

## What I need

Nothing. This is an outside seat's finding for the lead. It is the prototype and the second measurement behind `OUTSIDE-explore-no-raw-record.md`.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`.

**The prototype.** Commit `df9bc61a3` on my branch adds 25 lines to `packages/e2e-tests/src/ab-eval/compare.ts` (4 changed) and touches nothing else of the product. A comparison arm then keeps two files under `results/<arm>/`:

- `calls.jsonl`: each call's record as the gateways hand it to the driver (turn, caller, status, the usage that arrived, the time), which the driver so far held in memory for the row and dropped. The on/off evaluation writes the same records (`scripts/eval-ab.ts:455-464`).
- `readings.jsonl`, for an arm with the daemon: at each task's reading of the upkeep, the line of `/proc/<pid>/stat` and the size of each of the six files of the two stores.

The driver's unit tests pass with it (`bun test src/ab-eval/compare.test.ts`: 12 pass), and `tsc` and `biome` are clean on the file. For the eight arms of one run the two files are 148 kB together.

**The measurement: a second whole run, with the prototype.** `run-r2/` is the same workflow, labels and bounds as `run-r1/`, lived again at 04:01 UTC on 30 December (227 s, 151 calls at the model's boundary). The four sets of books, each scored by `accountant.ts` and laid beside the report's 96 cells (12 figures by 8 arms):

| the report's cells made again from | equal | not computable | run |
| --- | --- | --- | --- |
| A: the run's records (the arithmetic) | 96 | 0 | r1 and r2 alike |
| B: my ledger at the model's boundary and the keyed logs | 84 | 12 (`latency` 8, `index_upkeep` 4) | r1 and r2 alike |
| C: the files a run keeps by itself today (OpenCode's store, the keyed log) | 75 | 21 (`latency` 8, `index_upkeep` 4, `lost` 4, `missed_evidence` 2, `upkeep_tokens` 2, `replaced_entered` 1) | r1 and r2 alike |
| C with the prototype's two files | 81 | 15 (`latency` 8, `lost` 4, `missed_evidence` 2, `replaced_entered` 1) | r2 |

```
$ bun from-opencode-db.ts --dbs $S/ocdb2 --run $S/r2 --workflow $S/r2.workflow.json --out $S/r2.books.tsv --records-out $S/r2.books/records --books
from-opencode-db: equal: 448; the store states 0 where the row states null: 2; stopped: the row states the deadline: 2; times of 62 answered tasks: the row less the store is 5 to 29 ms, median 6 ms
$ bun accountant.ts --records $S/r2.books/records --labels $S/r2.labels.json --thresholds $S/r2.thresholds.json --scores $S/r2.scores.json --report $S/r2.report/report.md --out $S/r2.books/acc --quiet
$ grep ^report $S/r2.books/acc/table.tsv | cut -f4 | sort | uniq -c
     15 DIFFERENT
     81 equal
```

The six cells that come back are `index_upkeep` of the four arms with the daemon (the three sizes are the sums of the kept sizes; `processor_ms` is fields 14 and 15 of the kept line at 100 ticks a second; `product_calls` is the count of the kept call records under the task's turn) and `upkeep_tokens` of the two arms with memory on. The seven that stay out need what the store held and what the block held at each task: the record's own stage texts are the only copy of those, and a ledger of the requests gives them (B). The tables stand in `run-r2/tables/`.

**The same build against itself.** Between `run-r1` and `run-r2`, on one build and one host, with nothing else of mine running in r1 and my generated runs on one core beside r2:

| figure | r1 against r2, over the eight arms |
| --- | --- |
| `correctness`, `missed_evidence`, `stale_answers`, `duplicate_actions`, `lost`, `replaced_entered`, `calls`, `tokens`, `upkeep_tokens` | equal figure for figure |
| `latency`, median | 54/56, 106/108, 90/89, 83/86 (fresh `none`, `keyed`, `eidnara`, `eidnara_off`) and 55/56, 106/109, 100/99, 83/87 (aged): 0 to 4 ms apart |
| `latency`, 95th percentile (with 8 tasks, the slowest) | 0 to 19 ms apart (aged `eidnara_off`: 115 and 96) |
| `index_upkeep` | the stores' files equal; the write-ahead log 4 to 49 kB apart in the two `eidnara` arms; `processor_ms` 0 to 30 apart |
| the record's `elapsed_ms` above OpenCode's own clock | 5 to 30 ms, median 6 (r1); 5 to 29 ms, median 6 (r2) |

**One thing the kept call records show.** In an OpenCode arm the extractor's calls do not come to a gateway of the daemon's own: all 42 `memory_capture` records of the two `eidnara` arms of r2 carry `"role":"main"`, the gateway that also hears the agent. Whose call it is (`harness` or `product`, and so whether its tokens stand under `tokens` or under `upkeep_tokens`) is decided by the gateway's reading of the request's text (`classify`, `packages/e2e-tests/src/ab-eval/gateway.ts:184`), not by where the call came from. My own reading of the raw requests (the agent offers its tools, OpenCode's title call says what it is, the rest is the product's) gives the same owner and the same four token figures for the calls of all 64 rows of each run, so nothing is wrong today; a reader of `calls.jsonl` should know that the split is a judgment of text.

**What I would change.** The two files of the prototype, as the first two changes of `OUTSIDE-explore-no-raw-record.md`. I would not keep more in the driver: the last seven cells are better served by the ledger that a caller can already keep through `upstream` than by more files from the hand that writes the rows.

**Limits.** Two runs, OpenCode alone, a scripted model. The prototype's files are written by the driver, so they let a reader check the driver's sums and not its readings; the witness outside the driver is OpenCode's store for the harness's side and a caller's ledger for the model's boundary. `readings.jsonl` reads `/proc` a second time, a few microseconds behind the reading that the row states; in r2 the two agreed in all 32 rows.
