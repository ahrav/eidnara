# The outside seat h333 (use, ergonomics): the defaults on trial

This directory is the kit and the record of one bet of an outside seat of the campaign eid-1. It is no part of the
product and no ticket lands it. The seat was a person who must decide what to leave on: it listed every feature that
the documents state as on or off with no setting of the person's, ran the comparison of memory means
(`bun run eval:compare`) as the documents give it, looked for the figure of its report that speaks to each default,
turned each default the other way and read whether the report told the difference. The findings went to the lead as
requests; `requests/` holds a copy of each as it stood when this was pushed.

Host x86_64 (`uname -m`), default branch at `e35d9790b`, release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0,
Bun 1.3.14, Node 24.24.0, 10:56 to 12:40 UTC on 30 December 2026. Every model call was answered by the
repository's scripted model (`packages/e2e-tests/src/ab-eval/scripted-model.ts`); none left the host.

## What the branch changes outside this directory

Two commits on top of the default branch's tip.

- The prototype (`OUTSIDE-use-prototype-configuration-on-the-page`): `eval:compare --configuration <file>` lays a JSON
  object over the file of each arm with Eidnara and over its daemon's; the arm's head states it under
  `run.configuration`, and the report prints it under what the arm lived. Files: `packages/e2e-tests/scripts/eval-compare.ts`,
  `src/ab-eval/{arms,compare,usage}.ts` with their tests, `crates/eval-core/src/{compare,compare_report}.rs` with
  their tests and the fixture `run-invented-stated`, `docs/evaluator.md`, `packages/e2e-tests/README.md`.
- One hook that is not meant to land: `H333_NO_CAPTURE_WAIT` in `packages/e2e-tests/src/ab-eval/compare.ts`. With it
  set, no turn waits for the capture queue. The rows whose turned default stops capture need it, since the driver
  otherwise stands 480 s (`OUTSIDE-use-eight-minutes-then-a-log`).

## The files

| File | What it is |
| --- | --- |
| `compare-scripted.ts` | The wrapper, after the seat h304's: `main` of `scripts/eval-compare.ts` with the scripted model as its `upstream`, since the command line takes no model but the provider's. `H333_RUNNER`, `H333_NO_BUILD` and `H333_NO_ISOLATION` leave the builds and the isolation target out for a run of one arm, and `H333_DUMP` names a directory that takes each arm's first request whole. |
| `tide-gauge/` | The seat h304's workflow of 4 tasks with its labels, thresholds, truth and inputs: run 1, the command as the documents give it, both harnesses and four means. |
| `make-day.ts`, `harbor-day/` | The maker and the files of the day that folds once (5 tasks; 47 turns in the aged project, 11 in the fresh one), after the seat h290's day, with the inputs for OpenCode (window 96,000) and Pi (80,000). `H333_WITHOUT_TOOLS` writes the inputs without the tools that a turned default takes away. |
| `flips.tsv` | The table of the runs: 23 turned defaults, 3 controls and the run of four means, each with what is laid over the arm's file. |
| `flip.sh`, `batch.sh` | One run of the arm `eidnara` under one row, and all rows at once. A run's name is 19 bytes long, since a request holds its arm's path and the report counts the requests' bytes. |
| `project-file.sh`, `project-file/`, `project-day.sh` | The runs with no hook set, in which the workflow's project carries a file of its own, `.eidnara/eidnara.jsonc` or OpenCode's `opencode.jsonc`: the one way to turn a default by the documents alone. |
| `rows.ts`, `lay.ts` | The readers: one row a run, and each line of a run's report that the control's page does not hold. |
| `results/` | `rows-second-pass.md` (table 3), `rows-project-file.md` (table 4), `rows-through-the-flag.md` (the prototype's confirmation), `lines-second-pass.md` (every changed line), four reports as written, the two logs of the eight minutes, and `reviewer-on-memory-tool.diff`: what the first request of a Pi arm gains in the tool `eidnara_memory` with the reviewer on, each line cut at 400 bytes. |
| `requests/` | The bet, the table in four parts, the findings, and the result. |

## To make the runs again

In a clone at this branch's head, with `bun install --frozen-lockfile`, the release `direct_host_fixture`
(`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`), the debug
`eval_runner` (`cargo build -p daemon --example eval_runner --features eval-runner --locked`), the addon
(`bun run --cwd packages/shm-native build:native`), the bundles (`bun run --cwd packages/e2e-tests eval:ab:build`),
OpenCode 1.19.6 and Node 24.24.0 on the PATH, and a scratch directory whose path is at most 25 bytes long:

```
outside/h333-ergonomics/batch.sh <scratch> outside/h333-ergonomics/flips.tsv 14
bun outside/h333-ergonomics/rows.ts <scratch>/r
bun outside/h333-ergonomics/lay.ts <scratch>/r
```

The 53 runs took 7 minutes on the seat's worker (96 cores), 14 at once; a run leaves about 700 kB once its arms'
directories are removed, and up to 1.1 GB while it lives. The first pass of the seat's runs went through an earlier
hook in `arms.ts` (`H333_OVERLAY`), which the flag of the prototype replaced; seven rows run again through the flag
gave the same scores (`results/rows-through-the-flag.md`).

## What a pass here leaves unestablished

The scripted model answers from what a request shows and uses no tool, hint or instruction of Eidnara's, so a default
that works through a model's judgement can cost in these runs and cannot earn. The daemon is the test fixture and its
search the fixture's scan. No sandbox stands on the seat's worker, so every run is a trial and none a run of record.
Tokens are the driver's estimate from the requests' bytes. One day of one shape; two runs a row.
