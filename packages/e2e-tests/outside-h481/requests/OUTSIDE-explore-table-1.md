OUTSIDE explore: table 1 of 3, one line an arm of the runs on the repository's two workflows

## What I need

Nothing. This is an outside seat's finding for the lead. It is a table, and the findings that read it are `OUTSIDE-explore-the-reader-forgives` and `OUTSIDE-explore-withdrawn-not-traced`.

## What I have

Seat outside-h481-fields, host x86_64, default branch at `ea0815e01d`, debug builds, OpenCode 1.19.6, scripted model, no provider, no run of record. Each run is `bun outside-h481/reader-compare.ts --out $S/<name> --workflow <w> --reader <r> --captures <c>` in `packages/e2e-tests` of `eid-outside/eid-1/outside-h481-fields`. A run's name says what it was given: `gen1`, `gen2` the repository's generator (`gen:1:xs`, `gen:2:xs`, 16 tasks), `inv` the invented workflow of `tests/compare-scripted.test.ts` (4 tasks); `cur` the repository's reader, `rep` the reader that names a replaced value wherever the request shows one; `plain` the extractor as the repository scripts it, `replaces` one that names the rule which a sentence corrects; `-2`, `-3` the same run again.

Columns: age, means, then `correct`, `missed`, `stale` as `eval_runner compare-score` printed them; then of the tasks with a replaced value how many model inputs show one (the prototype's `stale_evidence`, equal to the scorer's in every arm of the 42 runs, 244 of 244), how many of those show the current value too, how many show the replaced sentence itself; then the stale answers that each of the four readers gives from those same inputs (current, replaced, first, last); then how many lived answers equal the one computed from the record (1,392 of 1,392 over the first two tables, 2,324 of 2,324 over all three).

```
# gen1-cur-plain
fresh eidnara 12/16  4/13  0/1 | 1/1 1 1 | 0 1 1 0 | 16/16
fresh keyed    9/16  7/13  0/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 12/16  4/13  0/4 | 4/4 4 4 | 0 4 3 1 | 16/16
aged  keyed    9/16  7/13  0/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none     8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# gen1-cur-replaces
fresh eidnara 12/16  4/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
fresh keyed    9/16  7/13  0/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 12/16  4/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
aged  keyed    9/16  7/13  0/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none     8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# gen1-rep-plain
fresh eidnara 11/16  4/13  1/1 | 1/1 1 1 | 0 1 1 0 | 16/16
fresh keyed    8/16  7/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara  8/16  4/13  4/4 | 4/4 4 4 | 0 4 3 1 | 16/16
aged  keyed    5/16  7/13  4/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none     8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# gen1-rep-replaces
fresh eidnara 12/16  4/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
fresh keyed    8/16  7/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 12/16  4/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
aged  keyed    5/16  7/13  4/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none     8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# gen2-cur-plain
fresh eidnara 11/16  5/13  0/1 | 1/1 1 1 | 0 1 1 0 | 16/16
fresh keyed   10/16  6/13  0/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 11/16  5/13  0/5 | 5/5 5 5 | 0 5 3 2 | 16/16
aged  keyed   10/16  6/13  0/5 | 5/5 5 5 | 0 5 0 5 | 16/16
aged  none     8/16  8/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
# gen2-cur-replaces
fresh eidnara 11/16  5/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
fresh keyed   10/16  6/13  0/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 11/16  5/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
aged  keyed   10/16  6/13  0/5 | 5/5 5 5 | 0 5 0 5 | 16/16
aged  none     8/16  8/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
# gen2-rep-plain
fresh eidnara 10/16  5/13  1/1 | 1/1 1 1 | 0 1 1 0 | 16/16
fresh keyed    9/16  6/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara  6/16  5/13  5/5 | 5/5 5 5 | 0 5 5 0 | 16/16
aged  keyed    5/16  6/13  5/5 | 5/5 5 5 | 0 5 0 5 | 16/16
aged  none     8/16  8/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
# gen2-rep-replaces
fresh eidnara 11/16  5/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
fresh keyed    9/16  6/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none     8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara 11/16  5/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
aged  keyed    5/16  6/13  5/5 | 5/5 5 5 | 0 5 0 5 | 16/16
aged  none     8/16  8/13  0/5 | 0/5 0 0 | 0 0 0 0 | 16/16
# inv-cur-plain
fresh eidnara   4/4   0/3  0/1 | 1/1 1 1 | 0 1 1 1 | 4/4
fresh keyed     4/4   0/3  0/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   4/4   0/3  0/2 | 2/2 2 2 | 0 2 1 1 | 4/4
aged  keyed     4/4   0/3  0/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-cur-plain-2
fresh eidnara   4/4   0/3  0/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh keyed     4/4   0/3  0/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   4/4   0/3  0/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  keyed     4/4   0/3  0/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-cur-plain-3
fresh eidnara   4/4   0/3  0/1 | 1/1 1 1 | 0 1 1 1 | 4/4
fresh keyed     4/4   0/3  0/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   4/4   0/3  0/2 | 2/2 2 2 | 0 2 1 1 | 4/4
aged  keyed     4/4   0/3  0/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-cur-replaces
fresh eidnara   4/4   0/3  0/1 | 1/1 1 0 | 0 1 0 1 | 4/4
fresh keyed     4/4   0/3  0/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   4/4   0/3  0/2 | 1/2 1 0 | 0 1 0 1 | 4/4
aged  keyed     4/4   0/3  0/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-rep-plain
fresh eidnara   3/4   0/3  1/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh keyed     3/4   0/3  1/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   2/4   0/3  2/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  keyed     2/4   0/3  2/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-rep-replaces
fresh eidnara   3/4   0/3  1/1 | 1/1 1 0 | 0 1 0 1 | 4/4
fresh keyed     3/4   0/3  1/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none      2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara   3/4   0/3  1/2 | 1/2 1 0 | 0 1 0 1 | 4/4
aged  keyed     2/4   0/3  2/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none      2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
```

What the table shows, in the order of the findings. (1) Under the repository's reader and extractor (`*-cur-plain`) Eidnara and `keyed` read `stale 0` in every arm while every model input of a task with a replaced value shows it, with the replaced sentence: 1/1 and 2/2 (invented), 1/1 and 4/4 (seed 1), 1/1 and 5/5 (seed 2). (2) Lived under the second reader (`*-rep-plain`) those become stale answers, and on the aged generated projects Eidnara reads 8/16 and 6/16 against the harness alone's 8/16: on seed 2 it is below the harness alone, because its block puts a replaced rule beside a value that the asking session itself states. (3) With an extractor that names corrections (`*-replaces`) Eidnara's inputs show a replaced value only where the correction itself names it (invented: 1/1, 1/2; generated: 0), its scores are equal under both readers on the generated workflows (12/16, 11/16), and `keyed` falls to 5/16 under the second. (4) Three runs of `inv-cur-plain` differ in the two columns of the readers `first` and `last` for Eidnara alone (1 0 1 and 1 2 1), by the order of the block's lines.
