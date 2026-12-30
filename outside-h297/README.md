# Seat h297 (outside, explore, system): the provider says no

Campaign eid-1, 29 and 30 December 2026, default branch at `5bab9f454d4b`, host x86_64, release build of
`direct_host_fixture` with the pinned harness closures (Pi 1.10.0 under Node 24.24.0, OpenCode 1.19.6), Bun 1.3.14.
Every text is made up and no request left the host. These files drove the runs behind the requests
`OUTSIDE-explore-*` of this seat. They are a measurement's tools: no ticket lands them. The prototype that the runs
measured is four commits of this branch (`f59800032`, `8c061cdfc`, `ed0fa7e47`, `adfe55be2`, under
`crates/host-runtime/src/model_execution/`) and one patch that is no commit, `capture-queue-waits-as-one.patch` in
this directory, with which 14 of the daemon's unit tests of capture's rests fail.

## The programs

- `meter.mjs` (Node 24): seat h244's meter (`outside-h244/meter.mjs` on `eid-outside/eid-1/outside-h244-system`), the
  scripted model and the counting proxy in one process, with this seat's refusals. The control file's `refuse`
  names one refusal for a scope of purposes and a window of the wall clock: `{ kind, scope: "own" | "all",
  only: [purpose], from, until, retryAfter, ms }`. The kinds: `429`, `429ra` (with a `retry-after` header), `503`,
  `401` (an expired credential's words), `404` (a model at the end of its life), `quota` (429 with a spent quota's
  words), `stall` (a stream that sends its first bytes and no more), `nojson` (status 200 and an HTML body), `slow`
  (the answer held for `ms`). A typed turn that says `run the tool: <command>` is answered with one call of the
  harness's `bash` tool, so tool output comes back into the session.
- `day.ts` (Bun): seat h244's driver with this seat's day (`--day100`): a hundred typed turns in three sessions of
  two projects, sixteen with a tool call, three folds due in the long session, 34 rules typed and 6 corrected, one
  `/eidnara-aug`; `--review` runs the reviewer's passes at the day's end. `--refuse-kind` and its companions set the
  refusal from the first turn; the plan lifts it behind the day, types three more turns and reads once more. At each
  reading it writes what the product says (`session.status`, `status`, `memory.capture.status`, `/eidnara-status`)
  and what every SQLite file under the data root holds (rows by table, and which typed rules stand where). It writes
  each notice a harness is given to `notices.jsonl`.
- `pressure-plan.ts`, `more-plans.ts`: the plans of the other runs: a session whose window stays full while the
  summary is refused, three such sessions, and 560 rules typed while capture's calls are refused.
- `run-one.sh`, `launch.sh`, `kill-run.sh`, `wave1.sh`, `wave2.sh`, `wave3.sh`: one run with a meter, a temporary
  directory and a data root of its own; its start in the background; its end; the three sets of cells.
- `table.ts`, `final-table.sh`, `pressure-table.sh`: one row a run from its records. `gen-rows.sh` wrote every
  finished run's row into `rows.jsonl` (the day, the short day and the hour, each group against its own clean runs)
  and `pressure-rows.txt` (the full-window runs). `wait-for-a-run-once.patch` is the second patch that is no commit;
  its runs are named `*-w-*` and used `fixture-proto5`, the default branch with that patch alone. `archive.sh`: the records packed into
  `~/research/outside/runs/`.

The paths in these files are the seat's scratch paths and have to be changed to run them.

## The builds

`fixture-tip` is the default branch at `5bab9f454d4b`. `fixture-proto` is the first prototype commit (one breaker at
the supervisor), `fixture-proto2` the first two (the breaker, and a Pi child that sends its request once), and
`fixture-proto3` all three (a paused run carries the refused run's own failure), and `fixture-proto4` those and the
patch. Runs named `*-p-*` used `fixture-proto`, `*-q-*` `fixture-proto2`, `*-r-*` `fixture-proto3`, `*-s-*`
`fixture-proto4`, and every other run the default branch. The commit `adfe55be2` (the breaker's key holds the model)
was tested by its unit tests and ran in no cell.

## Limits

The model is a script that answers at once and states the window's use by script. One provider wire (Bedrock's
Converse stream, the repository's scripted peer's). OpenCode ran as `opencode serve` with no terminal attached, so
a notice that waits for a terminal is not seen here. One run a cell, beside two clean days of each harness whose
counts of the product's own calls were equal (145 and 145 in Pi, 146 and 145 in OpenCode).
