# The outside seat h449 (explore, fields): what each capability earned, by every combination of the switches

This directory is the kit and the record of one bet of an outside seat of the campaign eid-1. It is no part of the
product and no ticket lands it. The bet was placed for the source's statement O6.5: a support matrix tells tool
access, memory writes, automatic capture and history editing apart, and a feature is on by default only where it
earned a measured benefit. The README says under its matrix that "whether a capability earns its place by a measured
benefit is not measured by the repository's standing comparison yet". The seats h333 and h419 took that figure from an
arm with one switch off, and h419 from the carrier of a right answer in the one standing arm. This seat took it the
way two other fields take it: the design of experiments lives every combination of the switches (a full factorial),
and cooperative game theory divides the outcome among them so that the shares add up to the whole (the Shapley
value), and names what a set of switches earns only together or twice over (the dividend of a coalition). A compiler's
bisection of a failing input (delta debugging) does the same job for a list of switches that is too long for every
combination. The findings went to the lead as requests; `requests/` holds a copy of each as it stood when this was
pushed.

Host x86_64 (`uname -m`), 96 cores; default branch at `0c8b9e4804`; debug `direct_host_fixture` and `eval_runner`;
OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0; from 15:11 UTC on 31 December 2026. Every model call was
answered by the repository's scripted model (`packages/e2e-tests/src/ab-eval/scripted-model.ts`); none left the host.

## What the branch holds beside this directory

- **The outside seat h419's branch, merged in** (`169a90af48`): its kit under `outside/h419-system/` (the day of six
  tasks, `run.ts`, `one.sh`, the readers) and its prototypes and hooks in `packages/e2e-tests/src/ab-eval`,
  `crates/eval-core` and `docs/evaluator.md`. This seat's runs live through them: `H419_OVERLAY` lays a configuration
  over an arm, `--policy earn` is the scripted model that searches, and the step `call` is the agent's memory write.
- **One hook of this seat**, not meant to land: `H449_PI_ARGS` in `piArmLaunch` of
  `packages/e2e-tests/src/ab-eval/arms.ts` adds words to Pi's command line, so that an arm in Pi opens without a tool.
- **Two changes in h419's kit**: `makeWorldDay` of `outside/h419-system/world-day.ts` takes the files that each
  project holds beside the pair's own, as its day does, so that an arm of a generated day can carry OpenCode's tool
  switch; and `inputsOf` of `outside/h419-system/day.ts` states the tools of the arm with memory off without
  `eidnara_memory`, which the default branch of `0c8b9e4804` no longer offers there.

## The files

| File | What it is |
| --- | --- |
| `arm.sh` | One arm of a lattice: the comparison's arm `eidnara` with a chosen subset of six switches on (T tool access, W memory writes, C automatic capture, H history editing, B the block, N the search hint), in OpenCode or with `--harness pi` in Pi. |
| `lattice.sh` | Every arm of a lattice, some at a time: each combination of on and off for the switches at the free positions. |
| `shapley.ts` | The reader of a lattice: the arms, each switch's figure with one off, with one on, and its share, for right answers and tokens; the dividends of the coalitions; each answer's smallest sets; the arms that no other arm beats. |
| `shapley.test.ts` | Tests of the division, with expected values worked by hand or from the textbooks (`bun test outside/h449-fields`). |
| `spread.ts` | The same arm lived twice under two names, held equal or not in every figure. |
| `summary.ts` | A row a lattice: what all on has over all off, the sums of the one-off and one-on figures, the shares, how one switch off credits the added answers, the arms that beat all on. |
| `stale.ts` | The arms of a lattice in which an answer names a value that a correction replaced, and the answers. |
| `defaults.sh` | One arm in OpenCode with a chosen set of thirteen defaults off (ten members of the configuration's schema that are true, three tools that the plugin offers). |
| `reduce.ts` | The reduction of those defaults: a largest set that can be off together while every right answer of the arm with all on stays right, and the check that each default left on is needed. |
| `requests/` | The bet, the findings, the result's tables and the result, as filed. |
| `results/` | What the readers printed for each lattice and each reduction. The records, scores and run files of the runs stand in `~/research/outside/` on the seat's host. |

## To make the runs again

In a clone at this branch's head, with `/opt/node/line-24/bin` first on the PATH:

```
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
cargo build -p daemon --example eval_runner --features eval-runner --locked
bun run --cwd packages/shm-native build:native
bun run --cwd packages/e2e-tests eval:ab:build
S=$(mktemp -d "$TMPDIR/h449.XXXXXX")                 # at most some 30 bytes: an arm's data root has a bound
outside/h449-fields/lattice.sh "$S" oe3 123456 32    # OpenCode, the model that searches, 64 arms
outside/h449-fields/lattice.sh "$S" ot3 123456 32 --policy tip
outside/h449-fields/lattice.sh "$S" pe3 123456 24 --harness pi
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 outside/h449-fields/lattice.sh "$S" oe6 123456 40 --reads 64
outside/h449-fields/lattice.sh "$S" ow7 123456 32 --world 7
outside/h449-fields/lattice.sh "$S" pe6 123456 24 --harness pi --reads 64
outside/h449-fields/lattice.sh "$S" owe 123456 24 --world 11
H419_TIMEOUT=3300 H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 outside/h449-fields/lattice.sh "$S" ou7 123456 48 --world 7 --tier s
bun outside/h449-fields/shapley.ts "$S/r" oe3 1234   # the matrix's four columns, the block and the hint on
bun outside/h449-fields/shapley.ts "$S/r" oe3 123456
bun outside/h449-fields/stale.ts "$S/r" ou7
bun outside/h449-fields/reduce.ts "$S" ds
bun outside/h449-fields/reduce.ts "$S" dp --harness pi
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 bun outside/h449-fields/reduce.ts "$S" dl --reads 64
```

A run's name is 10 bytes (a prefix of 3, a dash, six bits), since a request holds its arm's path and the token
figures are the driver's estimate from the requests' bytes.

## What a pass here leaves unestablished

The scripted model takes a value wherever a request shows it and searches by a rule of h419's making, so a share
says what a capability can earn and cost on such a day; a live model can pass by what it is shown. The scripted
History Summarizer repeats what it is shown and the scripted answer to a harness's own summary is one constant, so
what history editing keeps past the window is the scripted peers'. The days are one seat's day of six tasks and
three pairs of the repository's generator. The daemon is the test fixture and its search the fixture's scan; no sandbox
stands on the seat's worker, so every run is a trial and none a run of record. Tokens are the driver's estimate from
the requests' bytes, with no price for a cached prefix. A share depends on which switches are free in the lattice.
