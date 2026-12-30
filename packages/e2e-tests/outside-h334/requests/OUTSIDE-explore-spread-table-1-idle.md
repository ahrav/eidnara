OUTSIDE explore: the spread, table part 1: twenty runs of the scripted comparison on the idle host

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The run that every part of this table is of (seat h334, explore, system; 30 December 2026):

- Build: `origin/main` at `e35d9790bf180de42d7945097c2d78759d98acc8` (the tip at 10:59 UTC), release builds of `direct_host_fixture` and `eval_runner` (`cargo build -p daemon --example <name> --features <feature> --locked --release`), the shared-memory addon (`bun run --cwd packages/shm-native build`) and both plugin bundles (`bun run --cwd packages/e2e-tests eval:ab:build`), each built once ahead of the first run.
- Host: x86_64 by `uname -m`, AMD EPYC 9R14, 96 cores on one socket, 369 GiB, the checkout and the runs on one NVMe volume (xfs); Bun 1.3.14, Node v24.24.0 first on the PATH, OpenCode 1.19.6.
- One run: `bun outside-h334/spread-run.ts --out <dir>` in `packages/e2e-tests` (the branch `eid-outside/eid-1/outside-h334-system`). It calls `main` of `scripts/eval-compare.ts`, the command behind `eval:compare`, and gives it what that function takes from a test: the scripted model and the invented workflow of `tests/compare-scripted.test.ts` (copied word for word: four tasks, a fresh project of two sessions and an aged one of four) as `upstream`, no second build of the bundles, the release `eval_runner`, and a starter that leaves out the isolation target, which gives none of the nine scores. The harness file is the tracked `harnesses/opencode.json`, the means are `none,keyed,eidnara,eidnara_off`, and no `--kind` is given: a trial, with the sandbox off and the fixture's scan as the search route. Each run lives its eight arms one after another, scores them with `eval_runner compare-score` and writes `report/report.md` with `eval_runner compare-report`. Nothing of the default branch is changed.
- A run's directory is of 31 bytes (`/data/tsw/tmp/h334.KwXwTv/r/a01`) but where a part says otherwise.
- Kept for every run: `records/`, `scores.json`, `report/report.md`, `work.json` and the run's log, on the branch under `packages/e2e-tests/outside-h334/runs/`.

Part 1 is the series `a`: 20 runs, one after another, nothing else of this seat running on the host but its own reads of finished runs, from 11:12:43 to 12:04:55 UTC (two hours of the clock). Each run ended with status 0 in 154.3 to 157.4 s. The command, in `packages/e2e-tests`:

```
./outside-h334/series.sh /data/tsw/tmp/h334.KwXwTv a 1 20 -
bun outside-h334/spread-digest.ts /data/tsw/tmp/h334.KwXwTv/r/a??
```

What the second command printed, whole:

Runs: 20. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

| figure | fresh/none | fresh/keyed | fresh/eidnara | fresh/eidnara_off | aged/none | aged/keyed | aged/eidnara | aged/eidnara_off |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 | 2/4 | 4/4 | 4/4 | 2/4 |
| missed_evidence | 2/3 | 0/3 | 0/3 | 2/3 | 2/3 | 0/3 | 0/3 | 2/3 |
| unseen_inputs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 | 0/2 | 0/2 | 0/2 | 0/2 |
| duplicate_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lost | capture 2 | none | none | capture 2 | capture 2 | none | none | capture 2 |
| replaced_entered | none | none | none | none | none | none | none | none |
| latency.p50 | moves | moves | moves | moves | moves | moves | moves | moves |
| latency.p95 | moves | moves | moves | moves | moves | moves | moves | moves |
| latency.censored | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| calls.model_calls | 4 | 8 | 5 | 5 | 4 | 8 | 5 | 5 |
| calls.tool_calls | 0 | 4 | 1 | 1 | 0 | 4 | 1 | 1 |
| tokens.tokens_in | 54853 | 115522 | 89390 | 87904 | 54849 | 115868 | 89977 | 87899 |
| tokens.tokens_out | 335 | 935 | 334 | 336 | 335 | 935 | 334 | 336 |
| tokens.lower_bound | false | false | false | false | false | false | false | false |
| index_upkeep | none |  |  |  | none |  |  |  |
| upkeep_tokens.tokens_in |  | 0 | 21207 | 0 |  | 0 | 21812 | 0 |
| upkeep_tokens.tokens_out |  | 0 | 524 | 0 |  | 0 | 524 | 0 |
| index_upkeep.log.bytes |  | 1880 |  |  |  | 3076 |  |  |
| index_upkeep.store.file |  |  | 1683456 | 897024 |  |  | 1785856 | 1789952 |
| index_upkeep.store.wal |  |  | 5685664 | 3502064 |  |  | 5636224 | 4206584 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | 7434656 | 4464624 |  |  | 7487616 | 6062072 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 20 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 52 | 56 | 61 | 16.1 | 13 of 19 | 9 |
| fresh/none | latency.p95 | 67 | 70 | 78 | 15.7 | 18 of 19 | 8 |
| fresh/keyed | latency.p50 | 97 | 99.5 | 104 | 7.0 | 17 of 19 | 8 |
| fresh/keyed | latency.p95 | 129 | 133.5 | 149 | 15.0 | 18 of 19 | 13 |
| fresh/eidnara | latency.p50 | 74 | 75 | 86 | 16.0 | 14 of 19 | 8 |
| fresh/eidnara | latency.p95 | 160 | 189.5 | 199 | 20.6 | 18 of 19 | 15 |
| fresh/eidnara | index_upkeep.processor_ms | 1270 | 1280 | 1290 | 1.6 | 8 of 19 | 3 |
| fresh/eidnara_off | latency.p50 | 76 | 77 | 83 | 9.1 | 14 of 19 | 6 |
| fresh/eidnara_off | latency.p95 | 156 | 158.5 | 173 | 10.7 | 17 of 19 | 8 |
| fresh/eidnara_off | index_upkeep.processor_ms | 1060 | 1120 | 1130 | 6.3 | 10 of 19 | 5 |
| aged/none | latency.p50 | 51 | 54 | 62 | 20.4 | 19 of 19 | 9 |
| aged/none | latency.p95 | 65 | 71 | 75 | 14.1 | 16 of 19 | 8 |
| aged/keyed | latency.p50 | 99 | 102 | 113 | 13.7 | 19 of 19 | 8 |
| aged/keyed | latency.p95 | 128 | 139.5 | 148 | 14.3 | 19 of 19 | 16 |
| aged/eidnara | latency.p50 | 84 | 86 | 91 | 8.1 | 15 of 19 | 6 |
| aged/eidnara | latency.p95 | 159 | 185 | 196 | 20.0 | 19 of 19 | 11 |
| aged/eidnara | index_upkeep.processor_ms | 1420 | 1430 | 1440 | 1.4 | 14 of 19 | 3 |
| aged/eidnara_off | latency.p50 | 75 | 77 | 88 | 16.9 | 13 of 19 | 7 |
| aged/eidnara_off | latency.p95 | 153 | 157 | 162 | 5.7 | 19 of 19 | 9 |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 | 1160 | 1170 | 0.9 | 9 of 19 | 2 |

How to read it. `lost` and `replaced_entered` list the stages with a count above 0. `latency.p50` and `latency.p95` are the two percentiles of the score `latency` in milliseconds (of four tasks, so the second fastest and the slowest). The bound on `index_upkeep` reads the sum of the store's three files, which is the row `index_upkeep.store (the bound's figure)`; no bound reads `processor_ms` or `product_calls` (`docs/evaluator.md`).

What it says:

- With nothing changed, on one idle host, over two hours of the clock, 140 of the 160 figures are one value in all 20 runs: correctness, missed evidence, stale answers, duplicate actions, the misses by stage, the calls, the tokens in and out, the upkeep's tokens, the log's bytes and the three sizes of the store, the write-ahead log among them. A single scripted run carries each of these on this host.
- The 20 that move are the two percentiles of `latency` of every arm and the daemon's `processor_ms` of the two arms with a daemon. The median latency of an arm spans 7 to 20 percent of its own median over 20 runs (7 to 14 ms), the slowest task 6 to 21 percent. `processor_ms` spans 10 to 20 ms on 1,160 to 1,430 ms in three arms and 70 ms (6.3 percent) in `fresh/eidnara_off`; the daemon's time is read in steps of 10 ms.
- The hour did not move a figure that stands still: no request holds the time, only the date (`Today's date: Wed Dec 30 2026`, in the system text of every request of the agent).

What a pass of this part leaves unestablished: it is one scripted model, which answers from what a request shows it, on one host and one day, with the sandbox off and the fixture's search route. It says nothing of a live model's spread, and nothing of the product's calls behind turns of history, which stand in no score (in run `a08` the product made one model call more behind one turn of history than in the other 19; a finding of its own follows when a run with the requests kept shows the call).
