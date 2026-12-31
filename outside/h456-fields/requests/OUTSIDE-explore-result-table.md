OUTSIDE explore: result table of the seat h456 (what was tried, what was seen, the count or the bytes)

## What I need

Nothing. This is an outside seat's result table for the lead, ahead of the result note.

## What I have

Seat h456 (explore, fields), 4 hours from 16:27 UTC on 31 December 2026, host x86_64 (`uname -m`), statement O6.3.
Default branch at a0b06f5f8 (fetched 16:29 UTC). Branch `eid-outside/eid-1/outside-h456-fields`, no pull request.
The bet: `OUTSIDE-explore-bet`. The findings: `OUTSIDE-explore-order-not-shown` (the tip),
`OUTSIDE-explore-registration-prototype` (the idea and its prototype), `OUTSIDE-explore-clean-checkout-unseen-edit`
(beside the bet). Records: `outside/h456-fields/records/` on the branch and `~/research/outside/` on the host.
The default branch moved to 7f07b722b1 during the seat (five merges, read at 18:59 UTC): of the command, its test,
the driver's directory, `crates/eval-core`, the runner's shell and the two documents, `git diff --stat a0b06f5f8
origin/main` names `crates/eval-core/fault-cases.tsv` alone, and `git merge-tree --write-tree origin/main HEAD` of
the branch ends 0. Nothing was run at that tip.

### 1. What a run of record shows of the order, tip against prototype

The command itself (`main()` of `packages/e2e-tests/scripts/eval-compare.ts`, `--kind`) over the invented harness of
`tests/compare-record.test.ts`, real `eval_runner` steps, by `outside/h456-fields/compare-order.measure.test.ts`.
Tip: five runs of the measurement (16:43, 16:50, 17:27, 18:00, 18:08 UTC), the last three in fresh worktrees of
a0b06f5f8, and ten more for the timing. Prototype: twelve runs from 16:59 to 18:36 UTC as it grew, and seventeen
more for the timing; the column is of the run of 18:36 at f7e8482caf. Every cell read the same in each run that held
it, but a11.

| case | planted behind the start | tip: exit, gate object, quality verdict | prototype: exit, gate object, what was printed |
| --- | --- | --- | --- |
| a0 | nothing | 0, yes (sha256 19d1ffebd0f5...), `none_right not_met` | 0, yes, names registration 07f8504cda64...; manifest, scores and report name labels 3bbf58d572c7..., thresholds 809baf37ad5e... |
| a1 | no thresholds file | 0, yes (same bytes), no verdict, "No bound was given: no figure here is held against one." | 1, none, "a run of record needs `--thresholds`, which its registration fixed ahead of it. Nothing was started." |
| a2 | thresholds rewritten ahead of the scoring step, after a record was read (`answer: UNKNOWN`) | 0, yes (same bytes), `met` | 1, none, "the run has no gate object", `{"no_gate":[{"not_scored_under":"thresholds"}]}` |
| a2b | thresholds rewritten while the isolation target runs | 0, yes (same bytes), `met` | 1, none, "the thresholds changed while the run was made" |
| a3 | finished control scored and reported again by hand under rewritten thresholds | 0 and 0, a second gate object, equal byte for byte; one report line differs (`not_met` to `met`) | 0 and 0, `{"no_gate":[{"not_scored_under":"thresholds"}]}`, no `gate.json` |
| a4 | labels rewritten ahead of the scoring step (`required: null`) | 0, yes (same bytes), `met` | 1, none, `{"no_gate":[{"not_scored_under":"labels"}]}` |
| a5 | second `held_out` run on another workflow | 0, yes (5d1e656082b1...), kind `held-out`, workflow `invented-workflow-2` | 1, none, "needs the held-out workflow of its registration; .../workflow-2.json does not open it" |
| a6 | the held-out pair under `--kind development` | 0, yes (782bdf2173a0...), kind `development`, evidence digest of the control (338efbc611ac...) | 1, none, "needs a harness that its registration does not hold out; .../outside.json is the held-out one, which runs under `--kind held_out` alone" |
| a7 | later run under rewritten thresholds | 0, yes (same bytes as a0), `met` | 1, none, "needs the thresholds of its registration; .../thresholds.json does not open it" |
| a8 | manifest's `started_at` rewritten to "before the thresholds" | 0, yes (same bytes); report: "- start: before the thresholds" | 0, yes (the control's bytes) |
| a9 | tracked registration edited, not committed | - | 1, none, "needs a clean checkout; `git status` shows changes" |
| a11 | a registration in the working tree alone under `git update-index --assume-unchanged` | - | at 73a0ac9d23: 0, yes, names a registration that no commit holds; from a11b33f3da on: 1, none, "needs the registration as its checkout's commit holds it; .../registration.json is another" |
| a10 | second registration committed behind the first, run under its opening | - | 0, yes, names registration dd7852d451aa...; `git rev-list --count HEAD -- <path>` prints 2 |
| x1 | tracked fault registry edited under `--assume-unchanged` (beside the bet) | 0, yes; manifest `"clean":true`; the report prints the planted row | the same |

Counts at the tip: 154 files a run directory, 0 of them naming the SHA-256 of either thresholds file or either
labels file, in each of nine run directories. On the prototype three files of a run name them (`records/manifest.json`,
`scores.json`, `report/report.md`) and `gate.json` names the registration.

### 2. The control's order read with git, sha256sum and jq alone (v1, prototype, 18:36 UTC)

```
registration_is_an_ancestor_of_the_run exit=0
commits_on_the_registration=1
registration_at_the_commit=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
registration_in_the_manifest=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
thresholds_file=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
thresholds_in_the_manifest=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
thresholds_of_the_scores=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
registration_in_the_gate_object=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
commitment_recomputed=df2fe00ffea9faa8b3c1bdf7a0b7789475257a037956070fd4a5e479679c73f4
commitment_at_the_commit=df2fe00ffea9faa8b3c1bdf7a0b7789475257a037956070fd4a5e479679c73f4
```

### 3. What the prototype costs

| what | measured | spread |
| --- | --- | --- |
| production lines | 250 (TypeScript 178, Rust 72), `git diff --numstat 46a8be0be0 f7e8482caf` over the seven production files | - |
| the registration's check, in the command | 2 to 4 ms | seven runs of one process, marks around the call |
| the check alone, first form (one git call, a 1 MiB workflow) | median 5.43, 5.37, 5.39 ms | three rounds of 200; 95th percentile 6.76, 6.63, 6.64 ms |
| a refused start | 5 to 12 ms | every refused case of twelve runs |
| a whole run of the invented harness, the same runs on both sides (the control 13 times in one process, the first left out) | round medians: tip 3,387 and 3,355 ms, prototype 3,352 and 3,356 ms (12 runs each); a slow mode of about +350 ms in 5 of 24 runs at the tip and 6 of 24 on the prototype | two interleaved rounds on an idle host, 18:53 to 18:56 UTC; no difference shown |
| a whole run within the measurement of the planted changes, where the two sides make other runs | fast mode: tip 3,353 ms (33 runs, 3,346 to 3,396), prototype 3,367 ms (17 runs, 3,330 to 3,380); slow mode: 3 of 36 runs at the tip, 7 of 24 on the prototype | four interleaved rounds, 18:42 to 18:46 UTC; the tip's round medians 3,355, 3,355, 3,355, 3,353; taken for the order of the cases by the row above |
| one binary of 804 MB read whole and hashed, as the command does | 518 to 824 ms, median 645 | eight repetitions in one process |
| the same read in blocks of 1 MiB | 512 to 516 ms, median 514, the same digest | eight repetitions, in turn with the row above |
| the prototype's first form, the four files behind the binaries | a whole run a median 57 ms longer than the tip's (3,411 against 3,354 ms) | three interleaved rounds, 18:14 to 18:17 UTC; the hashing step at the start 551 to 556 ms at the tip, 610 to 612 on the prototype |

### 4. Checks, each as run

| check | where | result |
| --- | --- | --- |
| `cargo fmt --all -- --check` | the Rust sources of the head | exit 0 |
| `cargo clippy -p eval-core -p daemon --all-targets --all-features --locked -- -D warnings` | the same | exit 0 |
| `cargo test -p eval-core --locked` | the same | every test file ok (32 result lines, 0 failed) |
| `cargo test -p daemon --example eval_runner --features eval-runner --locked` | the same | 29 passed |
| `tsc --noEmit` in `packages/e2e-tests`; `biome check` on the changed files | f7e8482caf | clean |
| `bun test scripts src` in `packages/e2e-tests` | f7e8482caf | 1,296 pass, 18 skipped, 0 fail, 86 files, 165 s |
| `bun test scripts/eval-compare.test.ts` | head, which adds the opening to one test | 39 pass, 0 fail |
| `bun test tests/compare-record.test.ts tests/compare-command.test.ts` | f7e8482caf | 20 pass, 0 fail, 108 s |
| `bun test src/ab-eval/harness-file.test.ts src/ab-eval/sandbox.test.ts tests/compare-scripted.test.ts` | b652c714d5 | 56 pass, 15 skipped (no `sudo` namespaces; a Pi asked for by a variable), 0 fail, 294 s |
| `bun test ./scripts` at the root | f6cf48a49c | 307 pass, 0 fail |
| `scripts/forbid-comment-markers.sh` | head | exit 0 |
| the new refusal test with the rule for `development` switched off | 73a0ac9d23 | fails, as it should |
| the two new rows of the table of changes with the end's look blind to the four files | 73a0ac9d23 | fail, as they should |
| the standing test of hidden places, which now holds the opening too, with the opening left out of the command's check | head | fails, as it should |
| GitHub's checks on the branch | after each push | none ran (`gh run list --branch` is empty) |

Not run: the workspace's other Rust suites, the real isolation target, a real harness, a daemon behind an arm.

### 5. What went wrong on the way, and what I did

| what | seen | done |
| --- | --- | --- |
| the measurement file stood under `packages/e2e-tests/tests/` | `bun test scripts src`: 4 fail, "missing manifest entries: tests/compare-order.measure.test.ts" (the package's manifest of modes) | moved to `outside/h456-fields/`; the suite then read 0 fail |
| the prototype asked git only whether the registration is tracked | case a11 at 73a0ac9d23: exit 0 and a gate object under a registration that no commit holds | the command reads the file against the blob at `HEAD` (a11b33f3da), with a test |
| the prototype named its four files behind the binaries | a whole run a median 57 ms longer than the tip's, in the step that hashes the binaries | named ahead of them (f7e8482caf); with the same runs on both sides no difference is then shown |
| with the files ahead, a removed program read as changed labels | the standing test "a binary changed: no program" failed | the end's look reads each file by itself (f7e8482caf) |
| the prototype's end look hashed every binary of a trial too | by reading the diff | one condition (ab0ffe3532) |
| `docs/evaluator.md` named the TypeScript form's schema words | `the_evaluator_document_names_the_schema_literals` failed | the section names the form by its file |
| one shell line of mine started `python3 --version` by mistake, its output discarded | against the lead's bound "start no Python interpreter" | nothing to undo; no Python was written or used; named here and in the result |
| `git stash` used once and popped in the same call | `git stash list` prints 0 lines | - |

### 6. Decisions that change what a ticket of this would deliver

1. The measurement and its records stand under `outside/h456-fields/` and in no package: the lead's bound that no
   measurement enters a tree that a ticket lands, and the package's own manifest.
2. The four files are named under the manifest's `binaries`: the mechanism that holds a file from start to end
   exists there, and the payload's manifest is the precedent. A member of its own is a change of the reader's form.
3. The rules of the report's step bind where the manifest names the files, so the stored invented run keeps its
   bytes, as #2625 does for `ran`.
4. An amended registration is shown and not refused; a trial is not held to the registration; one salt opens all
   four commitments. Each is listed as open in the prototype's request.
5. "One held-out harness and workflow" is read as: neither runs under `development`.

### 7. Further avenues, one line each

- `checkoutOf` in `eval-compare.ts`: count a file under `--assume-unchanged` or `--skip-worktree` as a change
  (`git ls-files -v`); x1 ended 0 with `"clean":true` over a planted row at the tip (own request).
- `binaryDigest` in `packages/e2e-tests/src/ab-eval/compare.ts`: hash in blocks; whole, the 804 MB runner took 518
  to 824 ms and the process held 3.3 GB, in blocks 512 to 516 ms (`outside/h456-fields/hash-in-blocks.ts`), and the
  whole runs' slow mode of about +300 ms goes with the read.
- The gate object and a verdict: `gate.json` holds nothing of the thresholds' verdicts at the tip or in the
  prototype; whether a gate that judges O6.3 should read `scores.json` beside it is a ruling.
- A trial of the held-out workflow leaves no trace that a later reader can find: a count of looks at the held-out
  pair would have to live with whoever holds the files.

### 8. Requests and answers

`OUTSIDE-explore-bet` (answered 16:49 UTC: received, ruling at the end of the seat), `OUTSIDE-explore-order-not-shown`
(answered 16:49: received), `OUTSIDE-explore-registration-prototype` (answered 17:47: received),
`OUTSIDE-explore-clean-checkout-unseen-edit` (answered 18:28: received), this table, and `OUTSIDE-explore-result`.
