# Outside seat h283: the scores of the comparison, read as a gauge

Nothing in this directory, and no plant of this branch, is meant to land. The seat (explore, system; 29 December
2026; for the source's statement O6.2) planted known degradations one at a time in one memory means of the scripted
comparison (`tests/compare-scripted.test.ts`) and read which of the scores of `eval_runner compare-score` moved.

- `calibrate.ts` lives the invented workflow once with one plant and scores it. A plant of the product stands behind
  the variable `H283_PLANT` (`crates/daemon/src/h283.rs`, the plugin's search rendering, the keyed log); a plant of
  the model wraps the scripted model in `calibrate.ts`; `<model>@<product>` names one of each.
- `table.ts <runs>` prints every run's scores, a line a means and age. `deltas.ts <runs>` prints each planted run
  against the range of the runs named `base-*`.
- `results/runs.tar.xz` holds the 33 runs behind the seat's table: for each the manifest and the records, the labels,
  `scores.json` (the tip's scorer), `scores-proto.json` (the prototype of `lost_between`), `work.json`, `run.json`
  and each plant's own log (`plant-<arm>.log`). `results/previews.tar.xz` holds 13 earlier runs that stand in no
  figure. `results/table.tsv` and `results/deltas.tsv` are the two prints over the 33 runs.
- `results/runs2.tar.xz` holds a second pass in OpenCode (18 planted runs, 3 baselines) and `results/runspi.tar.xz` the
  same plants under Pi (`--harness pi`; 20 planted runs, 3 baselines), each with its two prints beside it.
- `results/deadline.tar.xz` holds the two runs under a task deadline of 1,500 ms (`--deadline 1500`), with and without
  the plant `slow-2s`, and their scores under the invented bounds of `crates/eval-core/testdata/compare/thresholds.json`.
- `results/slow-client.tar.xz` holds the runs of `slow-2s-client` (the wait in the plugins' client, where the driver's own
  process is passed over) in OpenCode and in Pi, the plugin's log of one arm kept with `--keep-arms`, and a sweep of
  the wait (`H283_WAIT_MS` of 500, 1,000 and 1,500) in OpenCode.

To run one again, with the pinned OpenCode and Node on the path, the plugins built and the fixture and the scorer built
from this branch:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH bun outside-h283/calibrate.ts <run dir> --plant capture-half-a --means keyed,eidnara

The run directories of one table have names of one length: a request carries the path of the arm's project, so the
tokens score moves by about 7 tokens for 2 characters of the name.
