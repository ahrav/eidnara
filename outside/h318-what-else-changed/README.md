# What else changed (outside seat h318, explore, system)

An outside seat's kit, on a branch of its own (`eid-outside/eid-1/outside-h318-system`). It opens no pull request.

The comparison of memory means (`docs/evaluator.md`, "Comparison of memory means") says something only where one
thing differs between two of its rows. This directory lives the comparison whole with the repository's scripted
model and a made-up workflow, writes down everything that went into each arm, lays the arms side by side, and
changes one thing for one arm to see whether the run refuses, the report tells, or a figure moves in silence.

| File | What it is |
| --- | --- |
| `world.ts` | The seat's invented workflow of six tasks, its labels, the truth for the scripted model and the fixed inputs. The fresh and the aged project state the same current facts. `H318_WORLD=shared-tmp` adds a step that prints and one that leaves a note in the harness's scratch directory; `H318_WORLD=aged-differs` ends the aged project on another value. |
| `run.ts` | One whole run through `compare()` of `packages/e2e-tests/src/ab-eval/compare.ts`. Through three calls in `runArm` (commit `c57fe9a2e`) it writes `<out>.requests.jsonl` (every request at an arm's two gateways, whole), `<out>.procs.jsonl` (every process below the driver: ids, limits, working directory, environment as names with a digest of each value), `<out>.arms.jsonl` (each arm's start and end and the trees of its directories) and `<out>.stores/` (an arm's stores, copied ahead of its stop). `H318_PLANT_ARM` and `H318_PLANT` change one thing for one arm: `clock:<seconds>`, `env:<NAME>=<value>`, `window:<tokens>`, `output:<tokens>`, `model:<id>`, `file:<path below the arm's root>=<text>`, `bundle:<from>=><to>`. `H318_RECORD=off` sets no call. |
| `table.ts` | The arms of a run side by side, a cell at a time: heads, what each task was charged, the clock, the requests by caller, the processes and their environment, what the harness's shell saw, the directories. A row whose cells are equal is marked `=`. |
| `inherit.ts` | Reads a trace of the run's system calls (`strace -f`, the line stands at the file's head) for what each arm wrote and read outside its own directories, what it read that an earlier arm wrote, which programs it started and which sockets it reached beside the loopback. |
| `clock-shim.c` | The wall clock of a process moved by `H318_CLOCK_OFFSET_S` seconds, for `LD_PRELOAD` into the processes of one arm. |
| `runs/<name>/` | What each run left: `records.tar.xz`, `scores.json`, `report.md`, `side-by-side.md`, the run's inputs, and `inherit.md` for the traced runs. The requests, the processes and the traces stand compressed under `~/research/outside/runs` on the seat's host. |
| `requests/` | The seat's requests to the lead, as filed. `OUTSIDE-explore-result.md` names them. |

## Again

```sh
# needs OpenCode 1.19.6 and the Node of line 24 on PATH, `bun install`, the shared-memory addon, the plugin bundles
# (bun run --cwd packages/e2e-tests eval:ab:build) and the daemon's fixture (the run builds the debug one itself)
PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts "$(mktemp -d)/r"        # 8 arms, about 3 min
bun outside/h318-what-else-changed/table.ts <that out directory> > side-by-side.md

# one thing changed for one arm
H318_MEANS=none,eidnara H318_PLANT_ARM=h318-invented-opencode-fresh-none \
  H318_PLANT='file:work/AGENTS.md=Station notes: the tide sampling interval is 4417.\n' \
  PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts "$(mktemp -d)/p"

# score and report a run (cargo build -p daemon --example eval_runner --features eval-runner --locked)
target/debug/examples/eval_runner compare-score --run <out>/records --labels <out>.labels.json --out <out>.scores.json
target/debug/examples/eval_runner compare-report --run <out> --scores <out>.scores.json --out <out>.report
```

Six commits of this branch change files of the product, as proposals and for no pull request: `7caeb4495` (an arm's
directory names neither its age nor its means), `8cf57c435` (each arm has a `TMPDIR` of its own), `8f074a2fa` (a
task past a stated budget is written as censored by it), `1137610e5` (the manifest states the plugin that the arms
with Eidnara load), `ac9b8b5c4` (a head states what the driver saw that its arm had, and a cell agrees by it) and
`4fe0e49e1` (an OpenCode arm asks the registry of npm for nothing).
`9916b7d9f` is the seat h272's prototype of one `PATH` for the arms of a harness, taken over unchanged.
`c57fe9a2e` adds the three calls of the recorder to `runArm`.
