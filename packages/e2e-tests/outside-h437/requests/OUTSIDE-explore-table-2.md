OUTSIDE explore: table 2 of 2, the runs with the product's calls held back, and the runs in Pi

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, the same builds, runner and columns as `OUTSIDE-explore-table-1`. Pi is 1.10.0. `held` is the time in ms by which the runner held back every answer to a call of the product's own (`--product-delay-ms`), as a provider that takes that long for one extraction would; it is a time that I chose, not one that I measured at a provider. Every run is my own and none is a run of record.

OpenCode, my workflow, with the product's calls held back:

```
run         h   wf   wait     pace  gap   held  age    means    correct  missed  stale  lost@cap  stale@cap  p50  p95   w50   wmax  proc  pcalls
lwd05       oc  lag  settled  0     0     500   fresh  eidnara  10/10    0/9     0/3    0         0          83   1270  1268  1775  1690  10
lwd05       oc  lag  settled  0     0     500   aged   eidnara  10/10    0/9     0/3    0         0          85   1247  1267  1774  1800  10
ld05p250    oc  lag  paced    250   0     500   fresh  eidnara  1/10     9/9     3/3    9         3          127  1556  4     5     1430  0
ld05p250    oc  lag  paced    250   0     500   aged   eidnara  2/10     8/9     3/3    8         3          143  1559  4     5     1480  0
lq1         oc  lag  paced    250   0     500   fresh  eidnara  1/10     9/9     3/3    9         3          124  1587  3     5     1390  0
lq1         oc  lag  paced    250   0     500   aged   eidnara  2/10     8/9     3/3    8         3          150  1557  3     4     1480  0
ld05p1000   oc  lag  paced    1000  0     500   fresh  eidnara  10/10    0/9     0/3    0         0          90   1232  4     5     1600  0
ld05p1000   oc  lag  paced    1000  0     500   aged   eidnara  10/10    0/9     0/3    0         0          87   1262  4     5     1660  0
lwd2        oc  lag  settled  0     0     2000  fresh  eidnara  10/10    0/9     0/3    0         0          89   1243  2780  3289  1810  10
lwd2        oc  lag  settled  0     0     2000  aged   eidnara  10/10    0/9     0/3    0         0          85   1236  2779  3286  1940  10
ld2p0       oc  lag  paced    0     0     2000  fresh  eidnara  1/10     9/9     0/3    9         0          228  1552  4     5     1250  0
ld2p0       oc  lag  paced    0     0     2000  aged   eidnara  1/10     9/9     0/3    9         0          236  1562  3     6     1290  0
ld2p1000    oc  lag  paced    1000  0     2000  fresh  eidnara  2/10     8/9     3/3    8         3          83   1564  3     5     1440  0
ld2p1000    oc  lag  paced    1000  0     2000  aged   eidnara  1/10     9/9     3/3    9         3          86   1565  3     5     1400  0
lq2         oc  lag  paced    1000  0     2000  fresh  eidnara  2/10     8/9     3/3    8         3          83   1563  3     5     1450  0
lq2         oc  lag  paced    1000  0     2000  aged   eidnara  2/10     8/9     3/3    8         3          86   1561  3     4     1450  0
ld2p2000    oc  lag  paced    2000  0     2000  fresh  eidnara  7/10     3/9     3/3    3         3          84   1558  4     5     1480  0
ld2p2000    oc  lag  paced    2000  0     2000  aged   eidnara  7/10     3/9     3/3    3         3          86   1554  3     5     1580  0
ld2p2250    oc  lag  paced    2250  0     2000  fresh  eidnara  9/10     1/9     1/3    1         1          86   1556  4     5     1510  0
ld2p2250    oc  lag  paced    2250  0     2000  aged   eidnara  8/10     2/9     2/3    2         2          86   1552  3     4     1620  0
ld2p2500    oc  lag  paced    2500  0     2000  fresh  eidnara  10/10    0/9     0/3    0         0          86   1265  3     5     1540  0
ld2p2500    oc  lag  paced    2500  0     2000  aged   eidnara  10/10    0/9     0/3    0         0          87   1252  3     4     1690  0
```

Pi, my workflow:

```
run         h   wf   wait     pace  gap   held  age    means    correct  missed  stale  lost@cap  stale@cap  p50  p95   w50   wmax  proc  pcalls
piw1        pi  lag  settled  0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          44   154   762   764   1750  10
piw1        pi  lag  settled  0     0     0     fresh  keyed    10/10    0/9     0/3    0         0          13   119   0     0     -     -
piw1        pi  lag  settled  0     0     0     fresh  none     1/10     9/9     0/3    9         0          7    74    0     0     -     -
piw1        pi  lag  settled  0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          45   158   762   764   1810  10
piw1        pi  lag  settled  0     0     0     aged   keyed    10/10    0/9     0/3    0         0          13   120   0     0     -     -
piw1        pi  lag  settled  0     0     0     aged   none     1/10     9/9     0/3    9         0          7    72    0     0     -     -
pip0        pi  lag  paced    0     0     0     fresh  eidnara  8/10     2/9     2/3    2         2          40   153   3     4     1510  17
pip0        pi  lag  paced    0     0     0     aged   eidnara  9/10     1/9     1/3    1         1          41   156   3     3     1560  15
pip0b       pi  lag  paced    0     0     0     fresh  eidnara  9/10     1/9     1/3    1         1          40   155   4     4     1450  14
pip0b       pi  lag  paced    0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          39   152   4     4     1570  14
pip0c       pi  lag  paced    0     0     0     fresh  eidnara  10/10    0/9     0/3    0         0          42   152   3     4     1520  15
pip0c       pi  lag  paced    0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          40   153   4     4     1510  15
piq0        pi  lag  paced    0     0     0     fresh  eidnara  8/10     2/9     2/3    2         2          42   153   3     4     1500  17
piq0        pi  lag  paced    0     0     0     aged   eidnara  10/10    0/9     0/3    0         0          39   157   3     4     1530  16
pig5000     pi  lag  paced    0     5000  0     fresh  eidnara  10/10    0/9     0/3    0         0          40   153   3     3     1510  17
pig5000     pi  lag  paced    0     5000  0     aged   eidnara  10/10    0/9     0/3    0         0          42   149   3     3     1610  18
pip50       pi  lag  paced    50    0     0     fresh  eidnara  10/10    0/9     0/3    0         0          43   151   4     4     1610  10
pip50       pi  lag  paced    50    0     0     aged   eidnara  10/10    0/9     0/3    0         0          43   155   4     4     1670  10
pip100      pi  lag  paced    100   0     0     fresh  eidnara  10/10    0/9     0/3    0         0          44   153   4     4     1590  10
pip100      pi  lag  paced    100   0     0     aged   eidnara  10/10    0/9     0/3    0         0          44   160   3     4     1690  10
pid05w      pi  lag  settled  0     0     500   fresh  eidnara  10/10    0/9     0/3    0         0          43   153   1015  1266  1750  10
pid05w      pi  lag  settled  0     0     500   aged   eidnara  10/10    0/9     0/3    0         0          45   157   1014  1266  1870  10
pid05p250   pi  lag  paced    250   0     500   fresh  eidnara  3/10     7/9     3/3    7         3          38   152   4     4     1390  0
pid05p250   pi  lag  paced    250   0     500   aged   eidnara  3/10     7/9     3/3    7         3          40   153   3     3     1500  0
piq1        pi  lag  paced    250   0     500   fresh  eidnara  3/10     7/9     3/3    7         3          38   152   3     4     1450  0
piq1        pi  lag  paced    250   0     500   aged   eidnara  3/10     7/9     3/3    7         3          41   153   3     4     1510  0
pid05p1000  pi  lag  paced    1000  0     500   fresh  eidnara  10/10    0/9     0/3    0         0          44   154   3     4     1620  0
pid05p1000  pi  lag  paced    1000  0     500   aged   eidnara  10/10    0/9     0/3    0         0          45   158   3     3     1750  0
```

What the lines show, in words. A run as the driver lives it reads 10 of 10 with 0, 500 and 2,000 ms held back, in OpenCode and in Pi; its wait in the median reads 762, 1,268 and 2,780 ms in OpenCode and 762 and 1,015 ms in Pi, and stands in no file of the default branch's driver. A paced run reads 10 of 10 only where the pace is longer than the time held back by some hundreds of ms: with 500 ms held back, 1 to 3 of 10 at 250 ms and 10 of 10 at 1,000 ms in both harnesses; with 2,000 ms held back, 1 of 10 at 0 ms (nothing was stored in the arm's whole life), 1 or 2 at 1,000 ms, 7 at 2,000 ms, 8 or 9 at 2,250 ms and 10 at 2,500 ms. In Pi with nothing held back the pace of 0 ms sits on the edge: 8 and 9, 9 and 10, 10 and 10, 8 and 10 of 10 in four runs (and 10 and 10 in the one run with a gap of 5,000 ms between sessions, which one run cannot part from the edge), and 10 of 10 at 50 and 100 ms. `pcalls` reads 0 in the paced runs with a delay: a call of the product that ends behind the turn that caused it stands in no row of a paced record, which is a limit of the prototype and not a reading of the product.
