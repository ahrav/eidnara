# outside-h452: the kit of outside seat h452

Seat h452 of the campaign eid-1 (lens use, word ergonomics, statement O6.1), 31 December 2026, host x86_64.
Target: the tasks that an engineer brings to the comparison of memory means, that is a workflow file and its labels
file, as the surface on which "the same tasks on fresh projects and on aged projects with the same current facts" is
made. Every run here is the seat's own: a scripted model, made-up facts, no `--kind`, no thresholds. None is a run of
record. The branch opens no pull request.

## Which code a row is of

The tables and the findings are of the default branch at `0c8b9e4804`. This branch also holds two failing tests
(`26794e9e84`, `4595bbaedd`), a section of `docs/evaluator.md` on the workflow file (`187e0bc241`) and four prototypes:
the plan's check of a workflow and its labels (`412cecb35f` and `b39046e59e`: `packages/e2e-tests/src/ab-eval/file-pair.ts`,
its test, and the plan of `scripts/eval-compare.ts`), one line under the report's Limits (`758d269130`), the command
`eval:compare:pair` (`5eedd58b79`), and refusals of a workflow file that name what the form takes (`993a3ac585`). To
make a row of the default branch again, take the command's two files and the workflow's reader as that branch holds
them, and take them back afterwards; a report made with this branch's `eval_runner` holds one line more under Limits:

```sh
git checkout 26794e9e84 -- packages/e2e-tests/scripts/eval-compare.ts packages/e2e-tests/src/ab-eval/usage.ts packages/e2e-tests/src/ab-eval/workflow.ts
git checkout HEAD -- packages/e2e-tests/scripts/eval-compare.ts packages/e2e-tests/src/ab-eval/usage.ts packages/e2e-tests/src/ab-eval/workflow.ts
```

Builds: `cargo build -p daemon --example eval_runner --features eval-runner --locked` for every run; for the runs with
OpenCode also `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`
and `bun run --cwd packages/shm-native build:native`. Put `/opt/node/line-24/bin` first on the PATH of each command
that runs Bun.

## The scripts

| Script | What it does | How it is started |
| --- | --- | --- |
| `kit.ts` | writes the seat's hand-written pair (5 tasks, a fresh project of 3 sessions, an aged one of 6) and 20 slips of it, each one change that keeps the files' form: `workflow.json`, `labels.json`, `truth.json` (what the scripted reader knows) and `what.txt` for each state | `bun outside-h452/kit.ts <work>` |
| `run.ts` | one trial of `eval:compare` over a state's directory: the repository's `main`, the scripted model, and the invented harness (`none`, `keyed`) or with `H452_HARNESS=opencode` the tracked OpenCode file (all four means), or with `H452_HARNESS=pi H452_TOOLS=outside-h452/pi-tools.json` the tracked Pi file | `cd packages/e2e-tests && bun ../../outside-h452/run.ts <dir> [--plan]` |
| `slips.sh` | every state through `--plan`, a trial, the scoring step and the report; keeps each state's files and writes `table.tsv` from the steps' own lines | `bash outside-h452/slips.sh <work> <results>` |
| `check-states.ts` | the prototype's `checkFiles` over every state and over 80 pairs of the generator | `bun outside-h452/check-states.ts <work> > <results>/check-states.txt` |
| `make-table.sh` | `table.md` from `table.tsv` and `check-states.txt` | `bash outside-h452/make-table.sh <results> > <results>/table.md` |
| `oc.sh` | states with OpenCode 1.19.6 and all four means on the release `direct_host_fixture`; an arm with Eidnara has room for an `--out` of 56 bytes, so it runs each in a short directory | `bash outside-h452/oc.sh <work> <short scratch dir> <results> <state>...` |
| `gen.ts`, `truth-of-pair.ts` | road 1 of an author: a pair of the generator as a workflow file and its labels, and what the scripted reader knows of it | `cd packages/e2e-tests && bun ../../outside-h452/gen.ts <dir> [seed] [tier] [sessions] [turns] [replaced] [others]`, then `bun ../../outside-h452/truth-of-pair.ts <dir>` |
| `gen-grid.ts` | the generator's arguments as an author meets them: 960 histories of the tier `xs` and what each said | `bun outside-h452/gen-grid.ts` |
| `learn.sh` | road 2 of an author: a workflow file from nothing with the refusals of `--plan` as the one teacher, 30 tries | `bash outside-h452/learn.sh <dir with labels.json and truth.json> > learn.txt` |

## What stands here

- `results/`: the 21 states at the default branch (`<state>/` with the three files, `what.txt`, `plan.txt`, `run.log`,
  the records, `scores.json`, `work.json`, `report.md`), `table.tsv`, `table.md`, `check-states.txt`, `learn.txt`, and
  `generated-xs/` (the generated pair of seed 7, tier `xs`: labels, digests, the reader's truth, the report and scores of
  its trial with OpenCode, and its plan with the prototype; its workflow of 875 kB and its records of 8 MB are made again
  by `gen.ts` and `run.ts`), and `generated-xs-changed/` (the same pair with one turn added by hand to its aged project, a
  later change of one decision: the plan at the default branch and with the prototype, and the report of its trial).
- `results-oc/`: the base and four slips with OpenCode and all four means.
- `results-pi/`: the base and one slip with Pi and all four means; `pi-tools.json` holds the tools that Pi 1.10.0 offers under
  each means, as the command's refusals named them.
- `results-prototype/`: the plan of each state with the prototype, `check-states.txt`, `road-1/` (the command's line, the
  plan and the report of one generated pair with the first three prototypes), and `learn-with-prototype.txt` (the walk by
  the refusals with the fourth).
- `requests/`: the seat's requests as filed.

## Limits

One host; each state of `results/` twice with equal figures (P13 once), each run of `results-oc/` and `results-pi/` once. The scripted
reader answers the newest value of a subject that its request shows and opens no file, so the figures are a careful
reader's and no model's. The invented harness is the repository's test double and lives text steps alone, which is why
the generated pair, whose history reads files and runs commands, ran with OpenCode. The 20 slips are the seat's own.
