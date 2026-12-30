OUTSIDE explore: 13 of the report's 96 cells rest on readings that no file of the run keeps, and all 13 are in the arms with Eidnara installed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, one whole scripted run of the comparison of memory means (`outside/h309-second-accountant/run-r1/` on the branch `eid-outside/eid-1/outside-h309-system`; the run and its commands stand in `OUTSIDE-explore-table-1.md`).

**What I saw.** I made each record of the run a second time from the files that the run leaves in its own directory and from nothing else, and scored those with a second accountant that agrees with `eval_runner compare-score` on the run's own records in 96 of 96 cells. The files a run leaves are `records/`, `work.json`, each arm's home with OpenCode's own session store (`arms/<arm>/home/data/opencode/opencode.db`), a keyed arm's log and call log, and the plugin's log. From them:

```
$ bun from-opencode-db.ts --dbs $S/ocdb --run $S/r1 --workflow $S/r1.workflow.json --out $S/r1.ocdb.tsv --records-out $S/r1.own/records
from-opencode-db: equal: 448; the store states 0 where the row states null: 2; stopped: the row states the deadline: 2; times of 62 answered tasks: the row less the store is 5 to 30 ms, median 6 ms
$ bun accountant.ts --records $S/r1.own/records --labels ... --scores $S/r1.scores.json --report $S/r1.report/report.md --quiet
$ grep ^report $S/r1.own/acc/table.tsv | cut -f3,4 | sort | uniq -c
      8 calls	equal                 8 calls_missing_a_figure	equal      8 correctness	equal
      8 duplicate_actions	equal     8 stale_answers	equal             8 tokens	equal
      4 index_upkeep	DIFFERENT     4 index_upkeep	equal              8 latency	DIFFERENT
      4 lost	DIFFERENT             4 lost	equal                      2 missed_evidence	DIFFERENT
      6 missed_evidence	equal       1 replaced_entered	DIFFERENT      7 replaced_entered	equal
      2 upkeep_tokens	DIFFERENT     6 upkeep_tokens	equal
```

(The second command's output is folded into three columns here.) 75 cells come back exactly. The 8 of `latency` come back to within 30 ms: OpenCode's store holds its own clock for every message, and the record's `elapsed_ms` stands 5 to 30 ms above it (median 6 ms over 62 answered tasks). The other 13 do not come back, and every one of them is in an arm with the daemon: `index_upkeep` in `eidnara` and `eidnara_off` of both ages (4), `lost` in the same four (4), `missed_evidence` in `eidnara` of both ages (2), `upkeep_tokens` in `eidnara` of both ages (2), `replaced_entered` in aged `eidnara` (1). For the harness's own side every reading has a second witness: the answers, the stops, the agent's calls, their tokens in and out and the tool calls with their keys are equal in 448 of 448 fields between OpenCode's store and the driver's rows.

**Why.** Four readings have no file behind them:

1. The product's model calls. The driver holds each call's record in memory for the row and writes none (`packages/e2e-tests/src/ab-eval/compare.ts:654`, `onCall: (call, reported) => calls.push(...)`). The on/off evaluation writes the same records to `results/<arm>/calls.jsonl` (`scripts/eval-ab.ts:455-464`). So `upkeep_tokens` and `product_calls` stand in the record alone.
2. What the store held (`capture`) and how many texts it serves (`stored_memories`). The driver reads them from the running daemon (`memoryStages`, `storedStatements`), and the arm then deletes the daemon's data root at its stop (`removeFixtureRoot(this.dataDir)`, `packages/e2e-tests/src/rust-runner/hermetic-host.ts`). After a run no store of an Eidnara arm is left: right behind the run, `find $S/r1/arms -name '*.sqlite*' -o -name 'store.db*'` found none, and the only databases under `arms/` were OpenCode's.
3. The store's three sizes and the daemon's `processor_ms`: a `stat` and a line of `/proc/<pid>/stat` at the moment of the reading, of files and of a process that are gone afterwards.
4. What the plugin put into the request (`selection`, and through it `model_input`): the block stands in the request alone, and OpenCode's store holds the conversation without it.

**What a ledger gives back.** The driver takes its model as a value (`Comparison.upstream`), so its caller can keep a ledger of every request and answer without touching the product. `run-compare.ts` does (about 60 lines around the scripted model). With that ledger and the keyed logs, 84 of 96 cells come back (`from-ledger.ts`; 694 of 710 fields of the rows equal, the 16 that part being a marker and no figure), 9 of the 13 among them. What stays out is `index_upkeep` of the four arms with the daemon, and `latency`. The ledger also sizes a limit that the report states in words ("the product's calls behind the turns of history stand in no figure of this report"): the extractor made 18 calls in the fresh `eidnara` arm and 23 in the aged one (97,062 and 125,868 tokens in), and the report's `upkeep_tokens` holds the 8 a record that stand behind a task (45,036 and 46,260 tokens in), which is 46 and 37 percent of what the product read.

**What I would change, smallest first.**

- Write the gateways' call records of a comparison arm to `results/<arm>/calls.jsonl`, as `eval:ab` does: one `appendFileSync` in the `onCall` of `compare.ts`. It gives `upkeep_tokens`, `product_calls` and the harness's calls a file, and costs a few kilobytes an arm (the ledger of this run, with whole requests, is 4.3 MB, 38 kB compressed).
- Keep, for an arm with the daemon, the two stores as they stand at the last reading (or their sizes and digests) and the `/proc` line of each reading under `results/<arm>/`, ahead of the stop that deletes the data root. In this run that is 6 to 10 MB an arm (the store's file and its write-ahead log at the last reading).
- Say in `docs/evaluator.md`, under "The record of a run", which readings of a row have no file behind them, so that a reader of a report knows which cells are the driver's word alone.

**Limits.** One scripted run, OpenCode alone; a Pi arm keeps other files and I did not look at them. "Comes back" means equal in every printed figure for this run's tasks. The 448 equal fields compare OpenCode's store with the driver's rows, and both hear the same gateway: they are two witnesses of what the gateway answered and not of what a provider would bill.
