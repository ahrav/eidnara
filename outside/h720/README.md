# Outside seat h720 (explore, fields): two hands on one history

The seat's bet, for the source's statement O5.3: Eidnara edits a session's history (a fold: a summary in the place of
old messages), and the person edits the same history at the same moment by what the harness gives her. Each pair is
put at four moments (before the fold is chosen, while its summary is written, applied and not yet confirmed, right
behind the confirmation), in the cells where both overlap in time, and in the cells where a process is killed between
the two. Tree: `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`. Host: x86_64, 96 cores. No real model
was asked: Pi ran its faux provider, OpenCode the package's scripted provider, the daemon the fixture's deterministic
summarizer.

## What stands where

- `packages/e2e-tests/outside-h720/`: the rig. `driver.ts`, `child-pi.ts`, `cells.ts` and `analyse.ts` are the Pi
  half (80 cells and two for the clock); `oc-run.ts` is the OpenCode half (55 cells); `table.ts` writes the result
  table; `explore0.ts`, `explore-oc.ts` and `probe-oc-blocked.ts` are the first looks. The directory is outside the
  package's `tsconfig.json` and `biome.json`, and part of no check.
- `packages/pi-plugin/src/transform/pi-lines.ts`, its test, and 45 lines in `packages/pi-plugin/src/index.ts`: the
  prototype. It is off unless `H720_LINES` is `1` (a line shares the key of the line she left while one of its
  summaries ends on her path) or `2` (a line takes a key of its own as soon as one of them ends off her path).
- `outside/h720/requests/`: the seat's requests to the lead as they were filed.
- `outside/h720/judged/`: for each arm the reading of every request of every cell (`<arm>.md`) and the cost of each
  cell (`<arm>.cost.json`); `oc.md` for OpenCode. Arms: `tip`, `share`, `eager` with one summary a run, and `tip7`,
  `share7`, `eager7` with up to seven.
- `outside/h720/table/`: the result table in parts.
- `outside/h720/records/`: the records of the cells (`*.events.jsonl`, the session files), one archive an arm.
- `outside/h720/timing.txt` and `outside/h720/micro/`: the clock.

## How to run it

From `packages/e2e-tests`, with Bun 1.3.14, Node of line 24 first on the `PATH`, and the two builds that the
package's own tests need (`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked`
and the `shm-native` addon; for OpenCode also `bun run --cwd packages/opencode-plugin build`):

    bun outside-h720/driver.ts <out-dir> <scratch-dir> '^(?!Z-)' 12     # Pi, 80 cells, some 45 s
    bun outside-h720/analyse.ts <out-dir>                               # judged.md, judged.json, cost.json
    H720_LINES=1 bun outside-h720/driver.ts <out-dir-2> <scratch-dir> '^(?!Z-)' 12
    H720_ROWS=7 bun outside-h720/driver.ts <out-dir-3> <scratch-dir> '^(?!Z-)' 12
    bun outside-h720/oc-run.ts <research-dir> '' 10                     # OpenCode, 55 cells, some 2 minutes
    bun outside-h720/table.ts <research-dir> tip <table-dir>

Each cell starts a fixture daemon of its own on a data root under the scratch directory and removes that root at its
end.

## Added behind the first push

- `judged/tool54.md`, `judged/tool56.md`: the 80 Pi cells with a stored tool call at the fold's edge (`H720_TOOL_AT`).
- `judged/branchsum.md`: three cells of `/tree` with Pi's own summary of the branch that she leaves.
- `judged/oc.md` and `records/oc.tar.xz` also hold the eight cells `oc-A-*`: her act while the model answers.
- `table/pi-branchsum.rows` and `table/oc-mid.rows`: the rows of those cells for the result table.
- `judged/cut.md`, `judged/cut-share.md`, `judged/cut-eager.md` and their archives: the 39 cells in which Eidnara's
  edit is the cut of a tool's output that the agent asked for (`C-*` in `cells.ts`), at the tip and under each rule.
- `judged/share.md` and `judged/share7.md` are of the final code: the share rule goes by the session's id where the
  daemon holds no summary for any candidate. `judged/pi-rust-folding.final-code.txt` holds the counts of the
  repository's own folding test under the tip and each rule of that code.
- `packages/e2e-tests/outside-h720/fallback.ts` lists the summaries that begin at Pi's row; `table.ts` also writes
  the rows of the cut's cells.
- `judged/cut-shipped.md` and its archive: five cells of the cut under the shipped settings (`CS-*`). Their lines
  carry the reading's mark for an output that stands beside its request; under these settings that is as the README
  says until the first rewrite, so the cells are read by their sequence, as the request on the cut does.

## The second prototype

- `crates/daemon/src/transform.rs`, 87 lines (`requested_cuts_not_in_force` and its call in `apply_once`): with
  `EIDNARA_H720_CUTS` in the daemon's environment a cut is queued again where the window shows the agent's request
  for it and no cut of that target is frozen or queued. The driver sets the variable for the daemon where
  `H720_CUTS=1` stands in front of its line.
- `judged/cut-requeue.md` (the 39 cells of the cut), `judged/fold-requeue.md` (the 80 cells of the fold) and the
  archive `records/cut-shipped-requeue.tar.xz` (the five cells under the shipped settings) are its runs;
  `timing-cuts.txt` is its clock.
