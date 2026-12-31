OUTSIDE explore: table 3 of 3, the later runs: a larger generated workflow, Pi on a generated one, memory off, the same runs again, and the keyed search asked otherwise

## What I need

Nothing. This is an outside seat's finding for the lead. It is a table, and the findings that read it are `OUTSIDE-explore-the-reader-forgives` and `OUTSIDE-explore-keyed-always-searches`.

## What I have

The columns and the names are those of `OUTSIDE-explore-table-1`; every run here but the four `keyed` ones is lived under the second reader (`rep`). `gen3s` is the repository's generator at `gen:3:s` (42 tasks, 37 with a value, 2 with a replaced value on the fresh project and 8 on the aged one). `-off` runs `none`, `eidnara_off` and `eidnara`. `-keyedquestion` and `-keyednever` change the model's use of the keyed search alone (the repository's reader of values, `--means none,keyed`).

```
# gen3s-rep-plain
fresh eidnara     29/42 11/37  2/2 | 2/2 2 2 | 0 2 1 1 | 42/42
fresh keyed       25/42 15/37  2/2 | 2/2 2 2 | 0 2 0 2 | 42/42
fresh none        23/42 19/37  0/2 | 0/2 0 0 | 0 0 0 0 | 42/42
aged  eidnara     23/42 11/37  8/8 | 8/8 8 8 | 0 8 3 4 | 42/42
aged  keyed       19/42 15/37  8/8 | 8/8 8 8 | 0 8 0 8 | 42/42
aged  none        23/42 19/37  0/8 | 0/8 0 0 | 0 0 0 0 | 42/42
# gen3s-rep-replaces
fresh eidnara     31/42 11/37  0/2 | 0/2 0 0 | 0 0 0 0 | 42/42
fresh keyed       25/42 15/37  2/2 | 2/2 2 2 | 0 2 0 2 | 42/42
fresh none        23/42 19/37  0/2 | 0/2 0 0 | 0 0 0 0 | 42/42
aged  eidnara     31/42 11/37  0/8 | 0/8 0 0 | 0 0 0 0 | 42/42
aged  keyed       19/42 15/37  8/8 | 8/8 8 8 | 0 8 0 8 | 42/42
aged  none        23/42 19/37  0/8 | 0/8 0 0 | 0 0 0 0 | 42/42
# pi-gen1-rep-plain
fresh eidnara     11/16  4/13  1/1 | 1/1 1 1 | 0 1 1 0 | 16/16
fresh keyed        8/16  7/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none         8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara      8/16  4/13  4/4 | 4/4 4 4 | 0 4 3 1 | 16/16
aged  keyed        5/16  7/13  4/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none         8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# pi-gen1-rep-replaces
fresh eidnara     12/16  4/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
fresh keyed        8/16  7/13  1/1 | 1/1 1 1 | 0 1 0 1 | 16/16
fresh none         8/16  8/13  0/1 | 0/1 0 0 | 0 0 0 0 | 16/16
aged  eidnara     12/16  4/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
aged  keyed        5/16  7/13  4/4 | 4/4 4 4 | 0 4 0 4 | 16/16
aged  none         8/16  8/13  0/4 | 0/4 0 0 | 0 0 0 0 | 16/16
# ver-rep-plain-off
fresh eidnara       2/6   0/4  4/4 | 4/4 3 4 | 1 4 2 3 | 6/6
fresh eidnara_off   2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
fresh none          2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
aged  eidnara       1/6   0/4  5/5 | 5/5 4 5 | 1 5 4 2 | 6/6
aged  eidnara_off   2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
aged  none          2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
# ver-rep-replaces-2
fresh eidnara       5/6   0/4  1/4 | 1/4 1 0 | 0 1 0 1 | 6/6
fresh keyed         2/6   0/4  4/4 | 4/4 3 4 | 1 4 1 4 | 6/6
fresh none          2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
aged  eidnara       5/6   0/4  1/5 | 1/5 1 0 | 0 1 0 1 | 6/6
aged  keyed         1/6   0/4  5/5 | 5/5 4 5 | 1 5 1 5 | 6/6
aged  none          2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
# ver-rep-replaces-3
fresh eidnara       5/6   0/4  1/4 | 1/4 1 0 | 0 1 0 1 | 6/6
fresh keyed         2/6   0/4  4/4 | 4/4 3 4 | 1 4 1 4 | 6/6
fresh none          2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
aged  eidnara       5/6   0/4  1/5 | 1/5 1 0 | 0 1 0 1 | 6/6
aged  keyed         1/6   0/4  5/5 | 5/5 4 5 | 1 5 1 5 | 6/6
aged  none          2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
# inv-rep-replaces-2
fresh eidnara       3/4   0/3  1/1 | 1/1 1 0 | 0 1 0 1 | 4/4
fresh keyed         3/4   0/3  1/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none          2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara       3/4   0/3  1/2 | 1/2 1 0 | 0 1 0 1 | 4/4
aged  keyed         2/4   0/3  2/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none          2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-rep-replaces-3
fresh eidnara       3/4   0/3  1/1 | 1/1 1 0 | 0 1 0 1 | 4/4
fresh keyed         3/4   0/3  1/1 | 1/1 1 1 | 0 1 0 1 | 4/4
fresh none          2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  eidnara       3/4   0/3  1/2 | 1/2 1 0 | 0 1 0 1 | 4/4
aged  keyed         2/4   0/3  2/2 | 2/2 2 2 | 0 2 0 2 | 4/4
aged  none          2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-cur-plain-keyedquestion
fresh keyed         2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
fresh none          2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  keyed         2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
aged  none          2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# inv-cur-plain-keyednever
fresh keyed         2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
fresh none          2/4   2/3  0/1 | 0/1 0 0 | 0 0 0 0 | 4/4
aged  keyed         2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
aged  none          2/4   2/3  0/2 | 0/2 0 0 | 0 0 0 0 | 4/4
# ver-cur-plain-keyedquestion
fresh keyed         2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
fresh none          2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
aged  keyed         2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
aged  none          2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
# ver-cur-plain-keyednever
fresh keyed         2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
fresh none          2/6   4/4  0/4 | 0/4 0 0 | 0 0 0 0 | 6/6
aged  keyed         2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
aged  none          2/6   4/4  0/5 | 0/5 0 0 | 0 0 0 0 | 6/6
```

What the table shows. (1) On the larger generated workflow the picture of the smaller ones holds with more tasks: with the repository's extractor and the second reader Eidnara reads 23/42 on the aged project, the harness alone's figure, with 8 of 8 stale; the repository's reader gives the same inputs 31/42 and `stale 0` (the fifth group of columns, and `correct by reader` in the run's log). With an extractor that names corrections Eidnara reads 31/42 and `stale 0/8` under the second reader too, and `keyed` 19/42 and 8 of 8. (2) Pi on the generated workflow reads what OpenCode reads (`gen1-rep-plain`, `gen1-rep-replaces` of table 1). (3) `eidnara_off` reads what `none` reads under the second reader, so the control holds; on the aged project of `versions` Eidnara with its memory on reads 1/6 where the same harness with memory off reads 2/6. (4) Three runs each of `ver-rep-replaces` and `inv-rep-replaces`: every share and count equal in all three. (5) With the question's words for a query, or with no search, every score of `keyed` is the harness alone's.

Over the three tables: 41 runs, 238 arms, and the answer computed from the record's `model_input` equals the lived one in 2,324 of 2,324 tasks.
