# Outside seat h483 (use, ergonomics; statement O6.4)

The seat's records, 31 December 2026, 22:07 UTC onward, on a host of x86_64 (`uname -m`), at the default branch's
commit `ef6c644f22`. The target was the fault registry, `crates/eval-core/fault-cases.tsv`, as the engineer meets it
who has to run one row, read what the run says, and change the tree under it.

Nothing here is a ticket's change, and the branch opens no pull request.

## What stands where

- `../scripts/fault-case-run.ts` and `../scripts/fault-case-run.test.ts`: the prototype. `bun scripts/fault-case-run.ts`
  lists each row with the command that its evidence gives. `bun scripts/fault-case-run.ts <row number or case word>...`
  runs rows and ends at 1 where a row's test was skipped, ignored or filtered away, where its probe did not report, or
  where the real build's report does not pass its case file.
- `../scripts/fault-cases.test.ts`: the holder, made stricter as a second prototype. It fails a title that is switched
  off where it stands, a Rust test under a `#[cfg(...)]` that the jobs' runner is not known to meet, and a file in a
  directory of `tests/` whose target declares no module of it. `records/holder-prototype/summary.tsv` holds the same
  fifteen edits under it: thirteen named, against ten.
- `../packages/e2e-tests/tests/cassette-replay.test.ts`, `opencode-own-compaction.test.ts` and `rust-smoke.test.ts`: a
  third prototype, the block that fails a missing prerequisite under `EIDNARA_E2E_REQUIRE_PI=1`, with one sentence
  in `../packages/e2e-tests/README.md`. `records/require-prototype/` holds six files of the registry without the
  addon, with the switch (`-require-1`, each at status 1) and without it (`-require-0`, each at status 0), and the
  three changed files with the addon under the switch (`-present-require-1`, each at status 0). The block has a
  cost that the lead's ruling brought out: it is a second suite with a live test, so the mode manifest's validation no
  longer refuses cassette-replay or opencode-own-compaction once the first suite is skipped whole
  (`records/holder/E10b-validate-at-the-tip.log`, status 1, beside `E10b-validate-with-the-prototypes-block.log`,
  status 0).
- `../crates/eval-core/src/compare_report.rs` with its test, the stored page and one sentence of
  `../docs/evaluator.md`: a fourth prototype. The section "Fault cases" of a comparison's report opens with a paragraph
  that says what the table is and one line a case with its rows by `runs` word and its open gaps.
  `records/report/` holds the step's runs over the tree's sample run: with the sample's registry, with none and with
  the tip's 45 rows (`step-*.txt`, `sums.txt`: one gate object in all three), the section of the tip's registry before
  (`fault-section-tip.md`) and under the prototype (`fault-section-tip-prototype.md`).
- `../scripts/fault-case-closers.ts` with its test: a fifth prototype, which asks GitHub for the state of each issue
  that a row with a gap names as its closer and ends at 1 where one is not open.
- `requests/`: the requests to the campaign's lead as they stood at the seat's end, each with the lead's answer and
  ruling beside it: the bet, the findings, the result table and the result note.
- `records/rows/`: the output of each row run by the command that its own words give, and `results.tsv` with one line
  a run (row, exit status, seconds, the counts that cargo and Bun printed, the command). `r<nn>` is a Rust row, `t<nn>`
  a TypeScript row, `fx-*` the three runners of the case files, `iso-build-*` the isolation cases on a real build's
  daemon, `first-try/` the plain runs on the quiet host, `isolation-documented-command.log` the command that the head
  of `crates/daemon/tests/portable_isolation.rs` gives.
- `records/rows-noprereq/`: the eleven TypeScript rows on a checkout whose shared-memory addon is not built: by title,
  whole (`whole/`), and whole under `EIDNARA_E2E_REQUIRE_PI=1` (`require/`).
- `records/holder/`: fifteen edits under the holder `scripts/fault-cases.test.ts`: each edit's patch, the holder's
  output, and `summary.tsv` with the holder's words. `E12-isolation-target.log` is the isolation target with `mod
  case5` taken out; `E10b-row-run.log` is a row under `describe.skip`.
- `records/iso-records/`: the records that the isolation target wrote for cases 1, 5 and 6 on the fixture daemon and
  on a real build's daemon.
- `records/portable-build-report.json`: the real build's report over the 51 case files.
- `records/prototype-listing.txt`, `prototype-run-all.txt`, `prototype-run-ts-noprereq.txt`,
  `prototype-run-5-rows.txt`, `prototype-run-second.txt`: the prototype's listing, its run of all 45 rows (44 ran, row
  45 not run), its run of the eleven TypeScript rows without the addon (0 of 11 ran, exit 1), its first run, and a
  second run of 42 rows (41 ran).
- `records/census/require-without-addon.tsv`: each of the 79 files of the retained end-to-end suite without the addon
  under `EIDNARA_E2E_REQUIRE_PI=1`: file, status, passed, skipped, failed.
- `records/runs-by-job.tsv`: each row with the job and the step of the workflow that start it.
- `records/closers-run.txt`: the run of `../scripts/fault-case-closers.ts` at the tip.
- `scripts/`: the seat's own scripts for the runs above. Their paths are those of the seat's host.

## Limits

One host, one commit, one run a row unless a record says more. A pass says that the named test passed here, not that
it would fail without its fault. The comparison (`eval:compare`) was not run; what its report prints of the registry
is read from the code and from the page that the tree keeps as the step's expected output.
