OUTSIDE explore: table 1 of 2, the runs in OpenCode with nothing held back

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture` (sha256 `0b709a686cbbab1ffccbdd9e6525bbfb75d04cc8077710beacb00a372a3b59af`) and `eval_runner`, OpenCode 1.19.6, the repository's scripted model, no provider. Every run is my own and none is a run of record. One line an arm, made by `packages/e2e-tests/outside-h437/table.sh` on the branch `eid-outside/eid-1/outside-h437-fields` from each run's `lag.json` and from the `scores.json` that `eval_runner compare-score` wrote. The same lines stand as `packages/e2e-tests/outside-h437/results/table.tsv` on the branch.

How to read a line: `run` is the run's directory; `wf` is the workflow, `inv` (the invented one of `tests/compare-scripted.test.ts`, four tasks) or `lag` (my own, ten tasks); `h` is the harness, `oc` for OpenCode; `wait` is `settled` (the driver waits behind each turn, as on the default branch) or `paced` (the wait taken out); `pace` and `gap` are `pace_ms` and `session_gap_ms`; `held` is the time by which every answer to a call of the product's own was held back, in ms; `correct`, `missed`, `stale` are the three shares of `compare-score`; `lost@cap` and `stale@cap` are `lost.capture` and `replaced_entered.capture`; `p50` and `p95` are the latency percentiles in ms; `w50` and `wmax` are the median and the greatest of the driver's wait behind a turn in ms, which only the prototype writes; `proc` is `processor_ms` and `pcalls` the `product_calls` of the upkeep.

```
run         h   wf   wait     pace  gap   held  age    means    correct  missed  stale  lost@cap  stale@cap  p50  p95   w50   wmax  proc  pcalls
w1          oc  inv  settled  0     0     0     fresh  eidnara  4/4      0/3     0/1    0         0          75   158   762   1270  1280  4
w1          oc  inv  settled  0     0     0     fresh  keyed    4/4      0/3     0/1    0         0          100  126   0     1     -     -
w1          oc  inv  settled  0     0     0     fresh  none     2/4      2/3     0/1    2         0          54   79    0     2     -     -
w1          oc  inv  settled  0     0     0     aged   eidnara  4/4      0/3     0/2    0         0          87   167   762   1269  1440  4
w1          oc  inv  settled  0     0     0     aged   keyed    4/4      0/3     0/2    0         0          100  137   0     1     -     -
w1          oc  inv  settled  0     0     0     aged   none     2/4      2/3     0/2    2         0          55   65    0     1     -     -
w2          oc  inv  settled  0     0     0     fresh  eidnara  4/4      0/3     0/1    0         0          84   203   763   1270  1240  4
w2          oc  inv  settled  0     0     0     aged   eidnara  4/4      0/3     0/2    0         0          86   168   762   1270  1440  4
p0          oc  inv  paced    0     0     0     fresh  eidnara  2/4      2/3     0/1    2         0          113  398   3     4     1190  3
p0          oc  inv  paced    0     0     0     fresh  keyed    4/4      0/3     0/1    0         0          100  129   0     1     -     -
p0          oc  inv  paced    0     0     0     fresh  none     2/4      2/3     0/1    2         0          57   68    0     1     -     -
p0          oc  inv  paced    0     0     0     aged   eidnara  4/4      0/3     0/2    0         0          195  251   3     4     1300  3
p0          oc  inv  paced    0     0     0     aged   keyed    4/4      0/3     0/2    0         0          101  133   0     1     -     -
p0          oc  inv  paced    0     0     0     aged   none     2/4      2/3     0/2    2         0          53   72    0     1     -     -
p0b         oc  inv  paced    0     0     0     fresh  eidnara  2/4      2/3     0/1    2         0          95   385   3     4     1180  3
p0b         oc  inv  paced    0     0     0     aged   eidnara  4/4      0/3     0/2    0         0          201  267   3     4     1280  3
p0c         oc  inv  paced    0     0     0     fresh  eidnara  2/4      2/3     0/1    2         0          120  363   3     4     1150  3
p0c         oc  inv  paced    0     0     0     aged   eidnara  4/4      0/3     0/2    0         0          191  238   3     4     1290  3
p100        oc  inv  paced    100   0     0     fresh  eidnara  4/4      0/3     0/1    0         0          97   319   3     4     1220  4
p100        oc  inv  paced    100   0     0     aged   eidnara  4/4      0/3     0/2    0         0          103  342   3     4     1320  2
p250        oc  inv  paced    250   0     0     fresh  eidnara  4/4      0/3     0/1    0         0          118  208   3     4     1210  1
p250        oc  inv  paced    250   0     0     aged   eidnara  4/4      0/3     0/2    0         0          119  227   3     4     1310  1
lq3         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          84   1238  763   1271  1690  10
lq3         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          85   1243  762   1270  1770  10
lw1         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          83   1255  762   1270  1700  10
lw1         oc  lag  settled  0     0     0     fresh  keyed    10/10    0/9     0/3    0         0          112  1284  0     1     -     -
lw1         oc  lag  settled  0     0     0     fresh  none     1/10     9/9     0/3    9         0          70   1125  0     2     -     -
lw1         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          84   1251  762   1269  1770  10
lw1         oc  lag  settled  0     0     0     aged   keyed    10/10    0/9     0/3    0         0          119  1272  0     1     -     -
lw1         oc  lag  settled  0     0     0     aged   none     1/10     9/9     0/3    9         0          73   1108  0     1     -     -
lw2         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          90   1233  763   1271  1610  10
lw2         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          82   1248  763   1273  1720  10
lw3         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          82   1258  763   1272  1570  10
lw3         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          83   1252  762   1270  1720  10
lp0         oc  lag  paced    0     0     0     fresh  eidnara  6/10     4/9     3/3    4         3          253  1567  3     4     1440  3
lp0         oc  lag  paced    0     0     0     aged   eidnara  6/10     4/9     3/3    4         3          237  1562  3     4     1480  4
lp0b        oc  lag  paced    0     0     0     fresh  eidnara  6/10     4/9     3/3    4         3          245  1583  3     5     1440  4
lp0b        oc  lag  paced    0     0     0     aged   eidnara  6/10     4/9     3/3    4         3          219  1569  3     4     1490  4
lp0c        oc  lag  paced    0     0     0     fresh  eidnara  6/10     4/9     3/3    4         3          364  1581  4     5     1320  4
lp0c        oc  lag  paced    0     0     0     aged   eidnara  7/10     3/9     3/3    3         3          363  1564  4     5     1480  4
lpc         oc  lag  paced    0     0     0     fresh  keyed    10/10    0/9     0/3    0         0          107  1286  0     1     -     -
lpc         oc  lag  paced    0     0     0     fresh  none     1/10     9/9     0/3    9         0          70   1135  0     1     -     -
lpc         oc  lag  paced    0     0     0     aged   keyed    10/10    0/9     0/3    0         0          108  1256  0     1     -     -
lpc         oc  lag  paced    0     0     0     aged   none     1/10     9/9     0/3    9         0          71   1133  0     1     -     -
lq0         oc  lag  paced    0     0     0     fresh  eidnara  7/10     3/9     3/3    3         3          377  1553  3     5     1450  5
lq0         oc  lag  paced    0     0     0     aged   eidnara  7/10     3/9     3/3    3         3          228  1540  3     4     1510  4
lg5000      oc  lag  paced    0     5000  0     fresh  eidnara  6/10     4/9     3/3    4         3          348  1568  3     4     1450  2
lg5000      oc  lag  paced    0     5000  0     aged   eidnara  7/10     3/9     3/3    3         3          240  1551  3     4     1500  4
lp50        oc  lag  paced    50    0     0     fresh  eidnara  9/10     1/9     1/3    1         1          350  1569  3     4     1500  7
lp50        oc  lag  paced    50    0     0     aged   eidnara  8/10     2/9     2/3    2         2          359  1574  3     4     1500  7
lp50b       oc  lag  paced    50    0     0     fresh  eidnara  9/10     1/9     1/3    1         1          348  1531  4     5     1490  5
lp50b       oc  lag  paced    50    0     0     aged   eidnara  9/10     1/9     1/3    1         1          353  1583  4     5     1570  7
lp50c       oc  lag  paced    50    0     0     fresh  eidnara  9/10     1/9     1/3    1         1          355  1578  4     5     1430  6
lp50c       oc  lag  paced    50    0     0     aged   eidnara  8/10     2/9     2/3    2         2          350  1573  4     5     1570  6
lp75        oc  lag  paced    75    0     0     fresh  eidnara  10/10    0/9     0/3    0         0          331  1543  4     5     1530  6
lp75        oc  lag  paced    75    0     0     aged   eidnara  10/10    0/9     0/3    0         0          331  1557  4     5     1580  7
lp100       oc  lag  paced    100   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          331  1242  3     5     1530  4
lp100       oc  lag  paced    100   0     0     aged   eidnara  10/10    0/9     0/3    0         0          322  1242  3     4     1590  4
lp100b      oc  lag  paced    100   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          338  1239  3     5     1490  4
lp100b      oc  lag  paced    100   0     0     aged   eidnara  10/10    0/9     0/3    0         0          342  1238  4     5     1580  4
lp100c      oc  lag  paced    100   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          317  1246  3     5     1470  4
lp100c      oc  lag  paced    100   0     0     aged   eidnara  10/10    0/9     0/3    0         0          340  1244  3     5     1520  4
lp250       oc  lag  paced    250   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          201  1257  3     4     1550  3
lp250       oc  lag  paced    250   0     0     aged   eidnara  10/10    0/9     0/3    0         0          188  1256  3     4     1630  3
lp500       oc  lag  paced    500   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          294  1241  3     4     1580  3
lp500       oc  lag  paced    500   0     0     aged   eidnara  10/10    0/9     0/3    0         0          289  1236  3     4     1670  3
```

What the lines show, in words: with `settled`, every Eidnara arm reads 4 of 4 or 10 of 10 and a wait of 762 or 763 ms in the median. With `paced` at 0 ms the invented workflow reads 2 of 4 on the fresh project in three runs of three, and my workflow 6 or 7 of 10 with 3 of 3 stale in four runs of four; at 50 ms 8 or 9 of 10; from 75 ms on 10 of 10. `none` and `keyed` read the same with and without the wait. A gap of 5,000 ms between sessions at a pace of 0 ms (`lg5000`) reads as no gap does. The latency of a task of my workflow in the median is 82 to 90 ms where the driver waits and 219 to 377 ms at a pace of 0 to 100 ms: on the fresh project of `lq0` against `lq3` the second task of each session took 377 to 399 ms where it took 81 to 86 ms, beside the product's own work at the session's start.
