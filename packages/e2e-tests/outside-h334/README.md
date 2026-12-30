# Outside seat h334 (explore, system): how far two runs of the scripted comparison differ

A measurement, not a change of the product: the scripted comparison of memory means of `origin/main` at `e35d9790b`
was run 116 times on one host (x86_64, 96 cores) with nothing changed, under load, held to two cores, and with one
thing changed at a time. The findings stand as requests to the campaign's lead, copied under `requests/`. Nothing here
is run by a gate, and no file of a ticket's tree is changed by the commit that adds this directory. A second commit holds
a prototype in `crates/daemon/src/memory_render.rs`, which the series `p` and `q` were made on.

## The runner and the series

- `spread-run.ts`: one whole scripted run, by `main` of `scripts/eval-compare.ts` with the scripted model and the
  invented workflow of `tests/compare-scripted.test.ts` as its upstream; the isolation target is left out.
- `reader-run.ts`: the same with a scripted reader that lets the later of two lines decide (`newestAnswer`).
- `pi-run.ts`: `spread-run.ts` with the harness Pi and its tools.
- `series.sh`, `series2.sh`: several runs one after another, each into a directory of its own; `load.sh`: the load.
- `launch/`: the commands of each series as they were started.

| series | runs | what |
| --- | --- | --- |
| `a01`..`a20` | 20 | nothing changed, one run at a time on the idle host |
| `b01`..`b23` | 10 | nothing changed, under 96 spinning shells, three runs at a time |
| `c01`..`c42` | 10 | nothing changed, each run held to two cores |
| `d01`..`d03`, `v01`, `v02` | 5 | nothing changed; `d` and `v02` in lanes of eleven cores, `v01` the first run of all |
| `r01`..`r03`, `or01`, `or11`, `or12` | 6 | the means in the reverse order |
| `op01`, `op02`, `op11` | 3 | the usual order, crossed with `or` in two lanes |
| `s01`..`s03` | 3 | an output directory of 24 bytes |
| `long-path-pad-xx-01`..`03` | 3 | an output directory of 47 bytes |
| `e01`..`e42` | 10 | `reader-run.ts`, the means `keyed` and `eidnara` |
| `p01`..`p42` | 10 | as `e`, on the prototype's fixture |
| `q01`, `q11` | 2 | `spread-run.ts` on the prototype's fixture |
| `f01`, `f11`, `k01`, `k11`, `w01`, `w11` | 6 | the driver's poll at 50, 250 and 1,000 ms (an environment variable of that series alone), on the prototype's fixture |
| `x01` | 1 | held to two cores, the means `eidnara` alone, the arms kept for the plugin's log |
| `y01` | 1 | `pi-run.ts`: the harness Pi, on the prototype's fixture |
| `ya01`..`ya10` | 10 | Pi, nothing changed, one run at a time on the idle host |
| `yc01`..`yc42` | 10 | Pi, each run held to two cores |
| `yb01`..`yb22` | 6 | Pi, under 96 spinning shells |

## What is kept

- `runs/<name>.tar.xz`: `records/`, `scores.json`, `report/report.md`, `work.json` and the log of each run.
- `out/`: the tables as the scripts printed them; `out/series.tsv`: each run's start, status, seconds and cores.
- `given/`: the workflow, the labels and the inputs that every run was given.
- `verdicts/`: the thresholds file of `OUTSIDE-explore-one-run-and-a-line` and the verdicts of the 20 idle runs.
- `bodies/`: every request that reached the scripted model in five runs (`v01`, `v02`, `b01`, `b11`, `c32`).
- `tests/`: what the daemon's library tests said of the prototype: one whole run, and the nine that failed in it run alone on the prototype and on the tip.
- `plugin-logs/`: the plugin's own log of three arms (`a11` aged, `x01` aged and fresh).

## The tables

```
bun outside-h334/spread-digest.ts <run dir>...                 # what every run states alike, and what moves
bun outside-h334/spread-across.ts <name>=<run dir>,... ...     # several series side by side
bun outside-h334/spread-pairs.ts [--tsv] <run dir>...          # two means of a cell: how often one run orders them wrongly
bun outside-h334/spread-rows.ts <out.tsv> <run dir>...         # row by row, with a digest of each stage's text
./outside-h334/block-order.sh <run dir>...                     # the order of the lines of Eidnara's memory block
```

A run directory is what `tar -xJf runs/<name>.tar.xz` leaves.
