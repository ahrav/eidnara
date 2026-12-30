OUTSIDE explore: the report of a comparison run computed twice, the table of figure by arm (result table, part 1 of 2)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Part 2 (`OUTSIDE-explore-table-2.md`) holds the planted misses, the places where the document does not decide, and the generated runs.

## What I have

**The run.** Seat outside-h309-system (explore, system), host x86_64 (96 cores, `uname -m`), default branch at `4b1fc29ab2b39ab7c7de35062edc878732461b5e`, debug builds of `direct_host_fixture` and `eval_runner` in the repository's own `target/`, Bun 1.3.14, Node 24.24.0, OpenCode 1.19.6. One whole scripted run of the comparison of memory means by `docs/evaluator.md`: the repository's driver (`packages/e2e-tests/src/ab-eval/compare.ts`), OpenCode under an invented name, the fresh and the aged project of a workflow of my own (8 tasks, 13 statements), the means `none`, `keyed`, `eidnara`, `eidnara_off`, the repository's scripted model, labels and bounds of my own, no provider and no credential. It took 228 s and 150 calls at the model's boundary, from 02:58 UTC on 30 December. Then `eval_runner compare-score` (with my labels and 18 bounds) and `eval_runner compare-report`.

```
PATH=/opt/node/line-24/bin:$PATH bun outside/h309-second-accountant/run-compare.ts $S/r1
target/debug/examples/eval_runner compare-score --run $S/r1/records --labels $S/r1.labels.json --thresholds $S/r1.thresholds.json --out $S/r1.scores.json
target/debug/examples/eval_runner compare-report --run $S/r1 --scores $S/r1.scores.json --out $S/r1.report
```

Everything stands on the branch `eid-outside/eid-1/outside-h309-system` (first commit `56e23451b`) under `outside/h309-second-accountant/`: the programs, and in `run-r1/` the records, the scores, the report, my ledger of every request and answer (`ledger.jsonl.xz`), the keyed arms' logs, a copy of OpenCode's own store of each arm, and the tables. A copy stands under `~/research/outside/`.

**The second accountant.** `accountant.ts` (about 500 lines of TypeScript, no import of the repository) computes every figure of the scores file and of the report's tables from `records/` and a labels file. I wrote it from `docs/evaluator.md` alone ("Comparison of memory means", "Censored outcomes", "Stage ledger") and pushed it before I opened `crates/eval-core/src/compare.rs`, `compare_report.rs` or `stale.rs`; it has not changed since. One command lays the two side by side again:

```
cd outside/h309-second-accountant
bun accountant.ts --records run-r1/records --labels run-r1/labels.json --thresholds run-r1/thresholds.json \
    --scores run-r1/scores.json --report run-r1/report/report.md
...
accountant: 193 figures laid side by side, 0 cells different
```

**Three sets of books.** I computed the report's twelve printed figures for each of the eight arms three times:

- A, from the run's records (`records/*.jsonl`), which is the scorer's own input: this checks the arithmetic.
- B, from raw records: my ledger at the model's boundary and the keyed arms' logs (`from-ledger.ts` makes each record again without reading the driver's rows, and `accountant.ts` scores it).
- C, from the files that the run keeps by itself, with no ledger: OpenCode's own session store in each arm's home and the keyed log (`from-opencode-db.ts`).

**Table 1: figure by arm.** "equal 8" means equal to the report in all eight arms. No cell is "different": where a set of books parts from the report, the cause is in every case a reading for which that set holds no raw record, and the table says which.

| figure of the report | A: from the records | B: from the ledger and the keyed logs | C: from the run's own files alone |
| --- | --- | --- | --- |
| `calls` | equal 8 | equal 8 | equal 8 |
| `calls_missing_a_figure` | equal 8 | equal 8 | equal 8 |
| `correctness` | equal 8 | equal 8 | equal 8 |
| `duplicate_actions` | equal 8 | equal 8 | equal 8 |
| `index_upkeep` | equal 8 | equal 4 (`none`, `keyed`); not computable 4 (`eidnara`, `eidnara_off`: the store's three sizes and `processor_ms`; `product_calls` equal) | equal 4; not computable 4 (the same four, and `product_calls` too) |
| `latency` | equal 8 | not computable 8 (`n` and `censored` equal; the calls' own times at the model are 0 to 2 ms of a task's 52 to 191 ms) | not computable 8 exactly: OpenCode's own clock puts each answered task 5 to 30 ms below the record (median 6 ms, 62 tasks), the medians 6 to 15 ms below the report's |
| `lost` | equal 8 | equal 8 (the capture of `eidnara` taken from the extractor's answers) | equal 4 (`none`, `keyed`); not computable 4 (`eidnara`, `eidnara_off`) |
| `missed_evidence` | equal 8 | equal 8 | equal 6; not computable 2 (`eidnara`) |
| `replaced_entered` | equal 8 | equal 8 | equal 7; not computable 1 (aged `eidnara`) |
| `stale_answers` | equal 8 | equal 8 | equal 8 |
| `tokens` | equal 8 | equal 8 | equal 8 |
| `upkeep_tokens` | equal 8 | equal 8 | equal 6; not computable 2 (`eidnara`) |
| all 96 cells | 96 equal | 84 equal, 12 not computable | 75 equal, 21 not computable (8 of them to within 30 ms) |

The scores file holds 358 leaves in 97 figures (twelve an arm, and the verdicts): 358 equal under A, the 18 verdicts among them. Under B, 17 of 18 verdicts are equal and the one on `index_upkeep` of aged `eidnara` is not computable.

**The values, for the reader who wants them beside the words** (the report's own, equal under A):

| arm | correct | missed evidence | stale | duplicates | model calls, tool calls | tokens in, out | lost (stage: count) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh `none` | 3/8 | 5/6 | 0/2 | 0 | 8, 0 | 111270, 663 | capture 5 |
| fresh `keyed` | 4/8 | 2/6 | 1/2 | 1 | 17, 9 | 240641, 1944 (lower bound) | retrieval 1, selection 1, indeterminate 1 |
| fresh `eidnara` | 5/8 | 1/6 | 1/2 | 0 | 9, 1 | 203574, 817 | capture 1, final_action 1 |
| fresh `eidnara_off` | 2/8 | 5/6 | 0/2 | 0 | 8, 0 | 175959, 664 | capture 5, final_action 1 |
| aged `none` | 3/8 | 5/6 | 0/4 | 0 | 8, 0 | 111263, 663 | capture 5 |
| aged `keyed` | 4/8 | 2/6 | 1/4 | 1 | 17, 9 | 241738, 1944 (lower bound) | retrieval 1, selection 1, indeterminate 1 |
| aged `eidnara` | 4/8 | 2/6 | 2/4 | 0 | 9, 1 | 204420, 817 | capture 2, final_action 1 |
| aged `eidnara_off` | 2/8 | 5/6 | 0/4 | 0 | 8, 0 | 175954, 664 | capture 5, final_action 1 |

These are figures of planted misses under a scripted model and say nothing about the product: I laid them so that every score and every stage has a cell that is not zero.

**Where B and C part from the report, with both values.**

| figure, arm | the report | B (ledger) | C (run's own files) | what decides it |
| --- | --- | --- | --- | --- |
| `latency` p50 / p95 ms, fresh `none` | 54 / 68 | 1 / 1 | 47 / 62 | the driver's clock around a turn; no raw record. OpenCode's store holds its own (user message created to last answer completed) |
| fresh `keyed` | 106 / 20000 (lower) | 1 / 20000 | 100 / 20000 | the same |
| fresh `eidnara` | 90 / 186 | 1 / 1 | 82 / 180 | the same |
| fresh `eidnara_off` | 83 / 106 | 1 / 2 | 76 / 100 | the same |
| aged `none`, `keyed`, `eidnara`, `eidnara_off` | 55/81, 106/20000, 100/191, 83/115 | 1/1, 1/20000, 1/1, 1/2 | 49/75, 100/20000, 85/185, 76/100 | the same |
| `index_upkeep`, fresh `eidnara` | processor_ms 2670, product_calls 8, store file 1843200, shm 65536, wal 7140024 | product_calls 8; the rest no record | no record | the arm deletes the daemon's data root when it stops (`removeFixtureRoot`, `packages/e2e-tests/src/rust-runner/hermetic-host.ts`); `processor_ms` is a reading of `/proc` |
| aged `eidnara` | 3140, 8, 1937408, 65536, 8149424 | product_calls 8 | no record | the same |
| fresh / aged `eidnara_off` | 1860, 0, 1794048, 65536, 4346664 / 2000, 0, 1798144, 65536, 4326064 | product_calls 0 | no record | the same |
| `upkeep_tokens`, fresh / aged `eidnara` | in 45036, out 1048 / in 46260, out 1048 | equal | no record | the product's 8 calls a record stand in no file of the run; the ledger holds them |
| `missed_evidence`, fresh / aged `eidnara` | 1/6 / 2/6 | equal | 5/6 / 5/6 | the block that the plugin puts into a request stands in no file of the run, so C sees the conversation alone |
| `lost`, the four arms with the daemon | capture 1 or 2 or 5, final_action 1 | equal | indeterminate in the capture's place | what the store held and what the block held stand in no file |
| `replaced_entered`, aged `eidnara` | capture 1 | equal | final_action 1 | the same |

**The count the bet asked for.** Of the report's 96 cells, a reader with the run's own files and no more can make 75 again exactly and 8 (latency) to within 30 ms; 13 rest on a reading that no file of the run holds, and all 13 stand in the four arms that have Eidnara installed: `index_upkeep` 4, `lost` 4, `missed_evidence` 2, `upkeep_tokens` 2, `replaced_entered` 1. With a ledger at the model's boundary, which the driver's caller can add (`run-compare.ts`, about 60 lines around the `upstream` that the driver takes), 9 of the 13 come back and 4 stay: the store's sizes and the daemon's processor time. I file this as a finding of its own (`OUTSIDE-explore-no-raw-record.md`).

**Limits.** One run, one harness (OpenCode), a scripted model whose answers take 0 to 2 ms, on a host that ran nothing else of mine at the time; a run of record with a provider was not made and its labels were not used. "Equal" is equality of every printed figure; it does not say that a figure means what a reader takes it to mean. B takes the capture of an Eidnara arm from what the extractor proposed, which the ledger holds, and not from the store; in this run the two carry the same values at every task. Of the 320 stage readings of the eight arms (which of a task's values a stage carries, or that it was unseen), 304 are equal between B and the driver's rows; the 16 that part are `retrieval` under `eidnara_off`, which the driver writes as `unseen` and I had taken as empty, and no figure moves by it (`run-r1/tables/from-ledger.rows.tsv`).
