OUTSIDE explore: table 3, the later runs: the repository's generated workflow, the product's own time behind a turn, and the sums over all paced runs

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, the same builds, runner and columns as `OUTSIDE-explore-table-1`; the driver is the branch's at `7604c60c1d` and the runner the one at the branch's head. Every run is my own and none is a run of record. `wf` `gen` is `buildPair(7, "xs", 16, {sessions: 2, turns: 5, replaced: 1, others: 1})` of the repository's own generator (16 tasks; 62 turns on the fresh project and 92 on the aged one).

```
run         h   wf   wait     pace  gap   held  age    means    correct  missed  stale  lost@cap  stale@cap  p50  p95   w50   wmax  proc  pcalls
lr0         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          84   1265  763   1270  1690  10
lr0         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          83   1235  762   1270  1770  10
ly3         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          83   1255  762   1272  1700  10
ly3         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          84   1264  762   1270  1690  10
lz3         oc  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          85   1254  762   1270  1700  10
lz3         oc  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          86   1245  762   1272  1710  10
ly0         oc  lag  paced    0     0     0     fresh  eidnara  6/10     4/9     3/3    4         3          361  1571  4     5     1440  4
ly0         oc  lag  paced    0     0     0     aged   eidnara  8/10     2/9     2/3    2         2          262  1549  3     5     1470  2
ly50        oc  lag  paced    50    0     0     fresh  eidnara  8/10     2/9     2/3    2         2          344  1577  4     5     1450  4
ly50        oc  lag  paced    50    0     0     aged   eidnara  9/10     1/9     1/3    1         1          349  1561  3     4     1560  7
lz50        oc  lag  paced    50    0     0     fresh  eidnara  10/10    0/9     0/3    0         0          362  1560  3     4     1500  5
lz50        oc  lag  paced    50    0     0     aged   eidnara  9/10     1/9     1/3    1         1          346  1574  3     4     1550  5
lr05        oc  lag  settled  0     0     500   fresh  eidnara  10/10    0/9     0/3    0         0          83   1268  1267  1776  1740  10
lr05        oc  lag  settled  0     0     500   aged   eidnara  10/10    0/9     0/3    0         0          83   1256  1266  1773  1810  10
lr2         oc  lag  settled  0     0     2000  fresh  eidnara  10/10    0/9     0/3    0         0          84   1232  2779  3286  1780  10
lr2         oc  lag  settled  0     0     2000  aged   eidnara  10/10    0/9     0/3    0         0          84   1233  2779  3288  1980  10
lyd2        oc  lag  paced    2000  0     2000  fresh  eidnara  7/10     3/9     3/3    3         3          82   1546  3     5     1530  0
lyd2        oc  lag  paced    2000  0     2000  aged   eidnara  7/10     3/9     3/3    3         3          87   1565  3     4     1590  0
gw1         oc  gen  settled  0     0     0     fresh  eidnara  10/16    6/13    0/1    3         0          77   1237  762   1272  2900  16
gw1         oc  gen  settled  0     0     0     fresh  keyed    7/16     9/13    0/1    0         0          193  1225  0     2     -     -
gw1         oc  gen  settled  0     0     0     fresh  none     5/16     11/13   0/1    8         0          60   1066  0     2     -     -
gw1         oc  gen  settled  0     0     0     aged   eidnara  10/16    6/13    0/4    3         0          82   1243  762   1269  4180  16
gw1         oc  gen  settled  0     0     0     aged   keyed    7/16     9/13    0/4    0         0          251  1270  0     2     -     -
gw1         oc  gen  settled  0     0     0     aged   none     5/16     11/13   0/4    8         0          54   1101  0     1     -     -
gp0         oc  gen  paced    0     0     0     fresh  eidnara  10/16    6/13    0/1    3         0          102  1551  3     5     2480  14
gp0         oc  gen  paced    0     0     0     aged   eidnara  10/16    6/13    0/4    3         0          101  1540  4     5     3360  15
gd05p0      oc  gen  paced    0     0     500   fresh  eidnara  10/16    6/13    0/1    3         0          79   1549  4     5     2170  0
gd05p0      oc  gen  paced    0     0     500   aged   eidnara  10/16    6/13    0/4    3         0          85   1569  4     7     2810  0
gwd2        oc  gen  settled  0     0     2000  fresh  eidnara  10/16    6/13    0/1    3         0          83   1255  2778  3290  3300  16
gwd2        oc  gen  settled  0     0     2000  aged   eidnara  10/16    6/13    0/4    3         0          80   1213  2778  3286  4850  16
gd2p0       oc  gen  paced    0     0     2000  fresh  eidnara  7/16     9/13    1/1    6         1          73   1518  4     5     2040  0
gd2p0       oc  gen  paced    0     0     2000  aged   eidnara  7/16     9/13    1/4    6         1          75   1553  4     5     2610  0
gd2p1000    oc  gen  paced    1000  0     2000  fresh  eidnara  10/16    6/13    0/1    3         0          81   1559  4     7     2410  0
gd2p1000    oc  gen  paced    1000  0     2000  aged   eidnara  10/16    6/13    0/4    3         0          85   1531  3     6     3170  0
pir0        pi  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          45   152   762   765   1720  10
pir0        pi  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          45   156   762   763   1810  10
piy3        pi  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          42   156   762   764   1660  10
piy3        pi  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          44   157   762   764   1800  10
piz3        pi  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          45   153   762   765   1720  10
piz3        pi  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          45   158   762   764   1830  10
piy0        pi  lag  paced    0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          42   154   4     4     1510  14
piy0        pi  lag  paced    0     0     0     aged   eidnara  9/10     1/9     1/3    1         1          40   154   4     4     1560  16
piz0        pi  lag  paced    0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          40   153   3     3     1510  16
piz0        pi  lag  paced    0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          39   155   3     3     1550  14
pir05       pi  lag  settled  0     0     500   fresh  eidnara  10/10    0/9     0/3    0         0          44   152   1015  1265  1780  10
pir05       pi  lag  settled  0     0     500   aged   eidnara  10/10    0/9     0/3    0         0          43   158   1014  1266  1850  10
piyd05      pi  lag  paced    250   0     500   fresh  eidnara  3/10     7/9     3/3    7         3          39   153   4     4     1410  0
piyd05      pi  lag  paced    250   0     500   aged   eidnara  3/10     7/9     3/3    7         3          41   161   4     4     1490  0
```

**The product's own time behind a turn** (`product_ms` of `work.json`, which the prototype takes from the gateways' records; 48 turns a run, settled runs of my workflow):

| run | harness | held back | least | median | greatest | the driver's wait, median |
| --- | --- | --- | --- | --- | --- | --- |
| `lr0`, `ly3`, `lz3` | OpenCode | 0 ms | 37, 38, 39 | 44, 44, 44 | 755, 740, 759 | 762 or 763 |
| `lr05` | OpenCode | 500 ms | 539 | 544 | 1,251 | 1,266 or 1,267 |
| `lr2` | OpenCode | 2,000 ms | 2,041 | 2,045 | 2,739 | 2,779 |
| `pir0`, `piy3`, `piz3` | Pi | 0 ms | 6, 6, 6 | 8, 8, 8 | 10, 11, 10 | 762 |
| `pir05` | Pi | 500 ms | 506 | 508 | 510 | 1,014 or 1,015 |

The greatest values in OpenCode are those behind a session's first turn. The three shares, the duplicate actions, the calls, the product's calls and the upkeep tokens of these runs are equal; the tokens differ by 8 of 231,513, the latency's median by 3 ms, the store's bytes with the moment of a checkpoint, and the processor time rises with the time held back (1,690 to 1,770 ms at 0 ms, 1,780 and 1,980 ms at 2,000 ms in OpenCode), which is the driver's own asks during its wait.

**The statement typed last before a session's close, over all 40 paced runs of my workflow** (served of asked; the 33 runs of `OUTSIDE-explore-the-curve` and seven later ones, `ly0`, `ly50`, `lz50`, `lyd2`, `piy0`, `piz0`, `piyd05`):

| harness | held back | pace | gap | served | stale |
| --- | --- | --- | --- | --- | --- |
| OpenCode | 0 ms | 0 ms | 0 | 1 of 30 | 29 |
| OpenCode | 0 ms | 0 ms | 5,000 ms | 0 of 6 | 6 |
| OpenCode | 0 ms | 50 ms | 0 | 18 of 30 | 12 |
| OpenCode | 0 ms | 75 to 500 ms | 0 | 36 of 36 | 0 |
| OpenCode | 500 ms | 250 ms | 0 | 0 of 12 | 12 |
| OpenCode | 500 ms | 1,000 ms | 0 | 6 of 6 | 0 |
| OpenCode | 2,000 ms | 0 ms | 0 | 0 of 6 | 0 (nothing stored) |
| OpenCode | 2,000 ms | 1,000 ms | 0 | 0 of 12 | 12 |
| OpenCode | 2,000 ms | 2,000 ms | 0 | 0 of 12 | 12 |
| OpenCode | 2,000 ms | 2,250 ms | 0 | 3 of 6 | 3 |
| OpenCode | 2,000 ms | 2,500 ms | 0 | 6 of 6 | 0 |
| Pi | 0 ms | 0 ms | 0 | 29 of 36 | 7 |
| Pi | 0 ms | 0 ms | 5,000 ms | 6 of 6 | 0 |
| Pi | 0 ms | 50, 100 ms | 0 | 12 of 12 | 0 |
| Pi | 500 ms | 250 ms | 0 | 0 of 18 | 18 |
| Pi | 500 ms | 1,000 ms | 0 | 6 of 6 | 0 |

**Six runs whose files I removed.** When I changed what the runner logs of an extractor's call, I removed the directories of six runs made minutes before (`lx3`, `lx0`, `lx50`, `lxd2`, `pix0`, `pixd05`) and made each again (`ly3`, `ly0`, `ly50`, `lyd2`, `piy0`, `piyd05`). Their printed scores were, fresh and aged: settled 10, 10; OpenCode paced at 0 ms 6 (stale 3 of 3), 7 (2 of 3); at 50 ms 9 (1 of 3), 10; with 2,000 ms held back at 2,000 ms 7, 7 (3 of 3 each); Pi paced at 0 ms 10, 9 (1 of 3); with 500 ms held back at 250 ms 3, 3 (3 of 3 each). They are in no table and no sum.
