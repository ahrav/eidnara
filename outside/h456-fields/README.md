# Outside seat h456 (explore, fields)

Campaign eid-1, 31 December 2026, 4 hours from 16:27 UTC, host x86_64. The seat holds no ticket and opens no pull
request. Its statement of the source is O6.3, and its bet is the first half of it: "quality and cost thresholds and one
held-out harness and workflow are fixed before the first run of record", read as a trial register, a sealed bid and a
version history read it.

## What stands on this branch

- `compare-order.measure.test.ts`: the measurement. It makes runs of record with the command itself over the invented
  harness, plants one change behind the start of each, and writes one JSON line a case. It is no test of the product
  and stands outside the package, whose manifest of modes lists every file under `tests/`.
- The prototype, in the tree: `packages/e2e-tests/src/ab-eval/registration.ts` with its test,
  `packages/e2e-tests/scripts/eval-register.ts`, the changes of `packages/e2e-tests/scripts/eval-compare.ts` and its
  test, of `crates/eval-core/src/compare.rs` and `compare_report.rs` with their test, and of
  `crates/daemon/examples/eval_runner/compare.rs`; `docs/evaluator.md` and `packages/e2e-tests/README.md` say what
  it does.
- `registration-check-cost.ts`, `hash-one-file.ts` and `hash-in-blocks.ts`: timings of the registration's check alone,
  of the command's digest of one file, and of that digest read whole against read in blocks: three microbenchmarks.
- `records/`: the lines of the runs that the requests cite, the small files of the last run at the default
  branch's tip and on the prototype, and under `timing/` the interleaved rounds that the timing rests on.
- `requests/`: the seat's requests as filed.

## Running the measurement

At the default branch's tip (a0b06f5f8), in a checkout or a worktree of it with this directory copied in:

```
cd packages/e2e-tests
H456_TABLE=<file> H456_KEEP=<dir> bun test ../../outside/h456-fields/compare-order.measure.test.ts --timeout 600000
```

On this branch, with the prototype:

```
cd packages/e2e-tests
H456_REGISTERED=1 H456_TABLE=<file> H456_KEEP=<dir> \
  bun test ../../outside/h456-fields/compare-order.measure.test.ts --timeout 600000
```

With `H456_BACK_TO_BACK=13` it makes the control thirteen times, one run behind the other, and no other case: the
rounds of the timing. It builds the debug `eval_runner` where `EIDNARA_E2E_EVAL_RUNNER_BIN` names none, and needs `git`, `jq` and
`sha256sum` on the PATH for the case that reads a run with those alone. Its temporary directory stands under `/tmp`,
where the sandbox of a run of record hides the labels.

## The cases

`a0` is the control. `a1` to `a8` are changes that a run of record should not survive: no thresholds; thresholds
rewritten ahead of the scoring step, while the isolation target runs, and behind the run with a second scoring; labels
rewritten; a second held-out pair; the held-out pair as a development run; a later run under other thresholds; the
manifest's `started_at` rewritten. `a9` to `a11` are changes of the registration itself. `v1` reads the control's
order with `git`, `sha256sum` and `jq` alone. `x1` stands beside the bet: a tracked file edited where `git status`
is told to pass over it.
