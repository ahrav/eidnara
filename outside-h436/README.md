# outside-h436: the scripts of outside seat h436

Seat h436 of the campaign eid-1 (lens use, word ergonomics, statement O6.1), 31 December 2026, host x86_64.
Target: the comparison of memory means when a run does not go whole, as its operator reads it. These scripts make each
row of the seat's tables again. Every run is the seat's own: hand-written records or a scripted model, made-up facts,
no `--kind`, no thresholds. None is a run of record. The branch opens no pull request.

## Which code a row is of

The seat's tables and findings are of the default branch at `9946d526c0`. This branch also holds a failing test, two
prototypes and their documents (`packages/e2e-tests/scripts/eval-compare.ts` and its test,
`crates/daemon/examples/eval_runner/compare.rs`, `packages/e2e-tests/README.md`, `docs/evaluator.md`). To make a row
of the tables again, take those files as the default branch holds them:

```sh
git checkout 9946d526c0 -- packages/e2e-tests/scripts/eval-compare.ts crates/daemon/examples/eval_runner/compare.rs
cargo +1.98 build --release -p daemon --example eval_runner --features eval-runner --locked
```

and for the rows "with the prototype" take them as this branch holds them.

## The scripts

| Script | What it does | How it is started |
| --- | --- | --- |
| `gen-base.sh` | writes the seat's hand-made run directory: 3 harnesses, 2 ages, 4 means, 3 tasks, labels | `bash outside-h436/gen-base.sh <dir>` |
| `states.sh` | 60 states of that directory, each one change, through `compare-score` and `compare-report` | `bash outside-h436/states.sh target/release/examples/eval_runner <work> <results>` |
| `check-ran.sh` | holds what each report names as ran against the records that stood | `bash outside-h436/check-ran.sh <results>` |
| `make-table.sh`, `table-states.tsv` | the table's rows from the steps' own lines, with the seat's reading of each line | `bash outside-h436/make-table.sh <results> <work> 1 60` |
| `driver-run.ts` | `eval:compare` with three `command` harnesses over the repository's invented harness program; scenarios `whole`, `last-arm-dies`, `first-arm-of-c-dies`, `tools-typo`, `second-model`, `other-version`, `last-arm-answers-no-task`, `labels-typo`, `slow` | `cd packages/e2e-tests && EIDNARA_E2E_EVAL_RUNNER_BIN=<eval_runner> bun ../../outside-h436/driver-run.ts <root> <scenario>` |
| `driver-run-plugin.ts` | `eval:compare` with OpenCode 1.19.6 or Pi 1.10.0 and the four means on the release `direct_host_fixture`; scenarios `whole`, `no-memory`; `H436_HARNESS=pi`, `H436_TOOLS=<file>` | the same, with `driver-run-plugin.ts`; it needs the fixture and the shared-memory addon built |
| `front.ts`, `front.sh`, `table-front.tsv` | 32 refusals of `eval:compare` ahead of its arms; the model's place ends the command where it would first ask | `bash outside-h436/front.sh <a root that driver-run.ts filled> <work> <results tsv>` |

Put `/opt/node/line-24/bin` first on the PATH of each command that runs Bun. The isolation target is not started by the
two wrappers, and they say so on their error stream.
