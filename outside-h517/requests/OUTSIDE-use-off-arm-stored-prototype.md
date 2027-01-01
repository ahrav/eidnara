OUTSIDE use: a prototype for row 1113 on the seat's branch: an arm with its memory off that stored a memory is named by the command and on the page (40 lines, its test fails at the tip)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). The prototype behind `OUTSIDE-use-off-arm-stored-count-by-hand` (row 1113 of the lead's list). It stands on the branch `eid-outside/eid-1/outside-h517-usability` as the commit `db03922b49`, cut from the default branch at `04aa09b269`; it opens no pull request and is no ticket's change.

**What it changes** (7 files, 38 lines added, 4 removed):

- `crates/eval-core/src/compare_report.rs`, `what_an_arm_lived`: where the head of an arm of `eidnara_off` counts stored memories above 0, its section gains one line, "- stored memories with its memory turned off: count N; the switch did not hold in this arm". A count of 0, or none stated, prints nothing, so every page of today keeps its bytes, the stored page of the tree among them.
- `packages/e2e-tests/src/ab-eval/compare.ts` and `usage.ts`: an arm's report gains `storedWhileOff`, and the command's closing lines gain "`<arm>`: Eidnara stored a memory with its memory turned off", which ends the command nonzero as "Eidnara stored no memory" does for an arm with memory on.
- One clause each in `docs/evaluator.md` ("The report of a run") and `packages/e2e-tests/README.md` ("The command ends nonzero …").
- Tests: `the_report_says_what_each_arm_lived` (`crates/eval-core/tests/compare_report.rs`) plants a count of 6 in the off arm's head and expects the line, and a count of 0 and expects none; `eval:compare`'s test (`scripts/eval-compare.test.ts`) gains the third cause of a nonzero end.

**The failing test.** With the test alone applied at `04aa09b269`, `cargo test --locked -p eval-core --test compare_report the_report_says_what_each_arm_lived` fails: `left: "- tasks: 4 answered, 0 not answered"`, `right: "- stored memories with its memory turned off: count 6; the switch did not hold in this arm"` (`outside-h517/prototype/01-test-at-the-tip-fails.txt`). The wrong implementation that it rejects is today's: an off arm's stored count read by nobody.

**On the records of a real trial.** The report's step of the prototype over the two hand-made directories of the earlier request: the control's page is byte for byte the page of the trial `t2` (`cmp` silent); the page of the record with a count of 6 differs from it in one line, the new one (`diff`: `87d86`).

**Checks run at the prototype, on this host:** `cargo test --locked -p eval-core` (0), `cargo fmt --all -- --check` (0), `cargo clippy --locked -p eval-core --all-targets -- -D warnings` (0), `cargo test --locked -p daemon --example eval_runner --all-features` (0, 29 passed), `bun test scripts/eval-compare.test.ts` (0, 45 passed), `bun test scripts/eval-ab.test.ts` (0), `bun test tests/compare-record.test.ts` (0, 12 passed), the package's `typecheck` (0) and `lint` (0, the 28 warnings of the tip), `bun scripts/check-doc-anchors.ts 04aa09b269` ("no citation fails"). Not run: `bun run check:repo` whole, the workspace's test shares, `tests/compare-scripted.test.ts`.

**What it leaves open.** No build whose off switch fails was made, so the command's new line was shown by the test's own report of an arm and not by a lived arm. The wording of both lines is a proposal. The finding on a failed isolation target (`OUTSIDE-use-isolation-failed-page-says-not-stated`) has no prototype.
