# The outside seat h419 (explore, system): a per-capability figure from the one arm that runs

This directory is the kit and the record of one bet of an outside seat of the campaign eid-1. It is no part of the
product and no ticket lands it. The bet was placed for the source's statement O6.5: a support matrix tells tool
access, memory writes, automatic capture and history editing apart, and a feature is on by default only where it
earned a measured benefit. The README says under its matrix that "whether a capability earns its place by a measured
benefit is not measured by the repository's standing comparison yet". The seat asked whether that figure can be read
from the arm `eidnara` that every comparison already runs, by the carrier that held each right answer's value, and
held that count against runs with one capability off. The findings went to the lead as requests; `requests/` holds a
copy of each as it stood when this was pushed.

Host x86_64 (`uname -m`), 96 cores; default branch at `4a6ff1b9eb`; debug `direct_host_fixture` and `eval_runner`;
OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0; 08:21 to 10:55 UTC on 31 December 2026. Every model call was
answered by the repository's scripted model (`packages/e2e-tests/src/ab-eval/scripted-model.ts`); none left the host.

## What the branch changes outside this directory

Prototypes, each off unless a run sets it, and hooks that are not meant to land as they stand.

- **The count by carrier** (`96f451293d`, `bab6f53793`, `05e5e8c33a`): `packages/e2e-tests/src/ab-eval/carriers.ts`
  cuts a task's last request by the product's own frames into `system`, `block`, `updates`, `summary`, `hint`,
  `search:<source>`, `tool:<name>`, `history`, `offer:product` and `offer:harness`; the driver states the parts in the
  row (`carried`); `crates/eval-core` reads the member and `eval_runner compare-score` writes the score `carried`
  (for each carrier the correct tasks whose value its part held, `alone` and `with_others`); the report prints it;
  `docs/evaluator.md` names both as a prototype. Runs made before `05e5e8c33a` hold the parts in `carriers/<arm>.jsonl`
  beside the records, which the readers here still take.
- **A write in a history, a search by the scripted model** (`a9c376d273`): a workflow step
  `{ "tool": "call", "name": ..., "input": ... }`, which an arm that does not offer the tool passes over, and
  `ScriptedTruth.searchesMemory`, with which the scripted model searches Eidnara's memory once where a task's request
  shows none of the task's values.
- **A turn of history lived through the harness's own compaction** (`3a47d4437b`): `H419_LIVE_THROUGH_COMPACTION` in
  `gateway.ts`, and `H419_HARNESS_COMPACTS` in the OpenCode arm of `arms.ts`.
- **Tests of the prototypes** (`a3342c06aa`, and with each prototype's commit): `carriers.test.ts`, the cases of
  `workflow.test.ts`, `scripted-model.test.ts` and `gateway.test.ts` that name the seat, and in `crates/eval-core` the
  tests `a_row_states_the_parts_of_its_request_or_leaves_them_out` and
  `a_correct_task_counts_under_each_carrier_that_holds_its_value`.
- **Hooks**: `H419_OVERLAY` (`ebbfc50898`, `arms.ts`) lays a JSON object over the file of an arm with Eidnara and over
  its daemon's; `H419_NO_CAPTURE_WAIT` (`compare.ts`) is for an arm whose capture a run turned off.

## The files

| File | What it is |
| --- | --- |
| `day.ts` | The seat's day of six tasks, each on a road of its own into a task's request, with its labels, the scripted model's truth and the fixed inputs. `--reads` sets how far the aged project's long session grows. |
| `world-day.ts` | A second day that is not the seat's: a pair of the repository's generator of worlds (`buildPair`, tier `xs` or `s`), split by the tree's `splitPair`. |
| `run.ts`, `one.sh` | One run: the comparison's `compare` on a day, then `eval_runner compare-score`; its name is 10 bytes long, since a request holds its arm's path. |
| `batch-1.sh` to `batch-9.sh`, `final.sh` | The seat's runs, all of a batch at once (there is no `batch-4.sh` and no `batch-8.sh`: their runs were started by hand, and `batch-6.sh` holds the fourth's). `final.sh` is the second pass at the branch's head: the batches 1, 2, 3, 5 and 6 again. |
| `table.ts` | A row a task: the answer, whether it is right, the carriers that hold its value. |
| `attribute.ts` | The count's prediction against the arm with one switch off, by a plan's name (`opencode-earn`, `pi-tip-64`, `w07oe`, ...); `--hint-of-fold` reads a search hint as the fold's own. |
| `ledger.ts`, `delta.ts`, `sums.ts`, `cost.ts`, `runs.ts` | What each switch held and what turned without it, with the tokens; an arm's figures beside its control's; an arm's sums; the bytes of each carrier; the list of the runs. |
| `tally.ts` | The sums over plans: for each switch the cells on which the count and the arm agree, the cells on which they part by kind, and the runs in which the count's two bounds fail. |
| `check-score.ts` | The score `carried` of `eval_runner compare-score` beside the kit's own count from the same rows and labels. |
| `requests/` | The bet, the findings, the result table's parts and the result, as filed. |
| `results/` | What the readers printed: `all-runs/` for the first pass with the two longer generated days (the sums over the eighteen plans in `tally.md`), `second-pass/` for the second pass at the branch's head, and the seat's dump of the request at which the harness alone left its script (`all-runs/mismatch-none-48.jsonl`). The records, scores and run files of the 240 runs stand in `~/research/outside/` on the seat's host. |

## To make the runs again

In a clone at this branch's head, with `/opt/node/line-24/bin` first on the PATH:

```
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
cargo build -p daemon --example eval_runner --features eval-runner --locked
bun run --cwd packages/shm-native build:native
bun run --cwd packages/e2e-tests eval:ab:build
S=$(mktemp -d "$TMPDIR/h419.XXXXXX")        # at most some 30 bytes: an arm's data root has a bound
outside/h419-system/final.sh "$S"           # about 100 runs
bun outside/h419-system/attribute.ts "$S/r" opencode-earn
bun outside/h419-system/ledger.ts "$S/r" opencode-earn
```

## What a pass here leaves unestablished

The scripted model takes a value wherever a request shows it, so "carried" means "shown": a live model can pass by
what it is shown, and the count is then an upper bound. The scripted History Summarizer repeats what it is shown and
the scripted answer to a harness's own summary is one constant, so what a fold keeps past the window is the scripted
peers'. The daemon is the test fixture and its search the fixture's scan; no sandbox stands on the seat's worker, so
every run is a trial and none a run of record. Tokens are the driver's estimate from the requests' bytes.
