# The measurement of outside seat h376 (explore, fields)

What the seat's findings on the comparison's `tokens` score were measured with. It is no part of the prototype in the
commits ahead of it and belongs to no tree that a ticket lands: a ticket that takes the prototype leaves this directory.
The findings stand as requests to the campaign's lead (`OUTSIDE-explore-*`, 30 December 2026).

Run each program from `packages/e2e-tests`, with the Node of line 24 first on the PATH and the daemon's
`direct_host_fixture` and `eval_runner` examples and both plugins built.

- `run-compare.ts`: one scripted comparison, the invented workflow of `tests/compare-scripted.test.ts`. `--out` names its
  directory. `--means`, `--model`, `--harness opencode|pi`. `--cache explicit|implicit` puts the cache model into the
  gateways. `--filler N --file-bytes B` puts N turns of plain work on files of B bytes ahead of each session, and
  `--window T` states the context window, under which the product folds. `--probe tools` has the scripted model call
  four tools in the task session. With `EIDNARA_E2E_REQUEST_TRACE` naming a directory the gateways keep every request.
- `cache-sim.ts`: replays such a trace through the cache model under a clock of its own (`--pace`, `--gap`) and prices
  what was read, written and read anew (`--marks`, `--read-weight`, `--write-weight`, `--detail <arm>`).
- `price-records.ts <records>` and `tables.ts <runs>`: a run's records summed as the scorer sums them and priced with
  `PRICE` of `src/ab-eval/results.ts`.

`plant-volatile-system.patch` is the planted fault of run d: a line of the agent's system prompt that changes on every
pass. `thresholds-plant.json` and `thresholds-weighted.json` are the thresholds files that the clean and the planted run
were held to.

The tables as measured on an x86_64 host, default branch at `5fb8a6860f`, OpenCode 1.19.6 and the pinned Pi:
`tables.md` (the lived runs), `sim-regimes.tsv` (the same requests under three clocks), `sim-fold.tsv`,
`sim-fold-60k.tsv`, `sim-fold-200k.tsv`, `sim-fold-implicit.tsv`, `fold-detail-e.tsv`, `fold-detail-e0.tsv`,
`fold-detail-h.tsv`, `sim-fold-pi.tsv` (the folds),
`capture-prefix-detail.tsv` (the extraction calls), `probe-tools-detail.tsv`, `pi-window-declined.log`.
