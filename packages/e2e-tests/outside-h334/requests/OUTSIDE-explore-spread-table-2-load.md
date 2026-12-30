OUTSIDE explore: the spread, table part 2: ten runs under a processor load, where the store's bytes and the order of two means move too

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). The run, the build (`origin/main` e35d9790b) and the host (x86_64, 96 cores) are those of part 1 (`OUTSIDE-explore-spread-table-1-idle`). Part 2 is the series `b`: the same run, nothing changed in it, while 96 shells spin on the host's 96 cores (`outside-h334/load.sh start <pid file> 96`: `bash -c 'while :; do :; done'`, started and ended by this seat, at no changed priority), three runs at a time, 10 runs in all, from 12:05:06 to 12:26:54 UTC. The load average was 101 to 109 while they ran. Each run ended with status 0, in 321 to 337 s (154 to 157 s on the idle host). From this series on, the runner also keeps each request that reached the scripted model (`--bodies`), which adds one digest a request to the driver's process; run `v01`, made that way on the idle host as the first run of all, stands inside the ranges of part 1 on 19 of the 20 figures that move (its median latency of `fresh/eidnara_off` is 87 ms against 76 to 83).

```
/data/tsw/tmp/h334.KwXwTv/launch-b.sh        # load.sh start, three lanes of series2.sh, load.sh stop
bun outside-h334/spread-across.ts idle=<the 20 runs a01..a20> load=<the 10 runs b01..b04, b11..b13, b21..b23>
```

What the second command printed, whole (a cell is the one value of a series, or its median with the least and the greatest):

| arm | figure | idle | load |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 284.5 (226 to 390) |
| fresh/none | latency.p95 | 70 (67 to 78) | 463.5 (260 to 500) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 579.5 (484 to 688) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 683 (618 to 899) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 372.5 (287 to 428) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 675 (558 to 750) |
| fresh/eidnara | index_upkeep.store.file | 1683456 | 1671168 (1671168 to 1683456) |
| fresh/eidnara | index_upkeep.store.wal | 5685664 | 5549704 (5121224 to 5549704) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7434656 | 7286408 (6870216 to 7286408) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1785 (1650 to 1830) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 348.5 (274 to 479) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 647 (561 to 910) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 1505 (1440 to 1610) |
| aged/none | latency.p50 | 54 (51 to 62) | 308.5 (225 to 380) |
| aged/none | latency.p95 | 71 (65 to 75) | 389.5 (321 to 492) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 592 (503 to 660) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 704 (629 to 788) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 365 (251 to 528) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 766.5 (577 to 819) |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1787904 (1785856 to 1830912) |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 5446704 (3646264 to 5965824) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 7300144 (5542712 to 7817216) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1960 (1860 to 2030) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 370.5 (342 to 460) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 673 (579 to 931) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1550 (1530 to 1660) |

134 of 160 figures state one value in every run of every series and are left out.

What it says:

- **Equal under load too** (one value in all 30 runs): correctness, missed evidence, stale answers, duplicate actions, the misses by stage, calls, tokens in and out, the upkeep's tokens, the keyed log's bytes, and the store's bytes of the arm with memory off. Load turned no answer and censored no task (`latency.censored` 0; the task deadline of this world is 120 s).
- **Latency**: the median is 4 to 6 times the idle figure (the slowest task 3.6 to 6.6 times), and the median's range within the series is 27 to 76 percent of itself where it was 7 to 20.
- **`processor_ms`**, the daemon's own processor time, is 34 to 40 percent higher under load (1,280 to 1,785 ms, 1,430 to 1,960 ms) and moves by 8 to 11 percent within the series. It is a running total of the daemon with its answers to the driver's own asks (`arms.ts`, `upkeepOf`), and the driver asks every 250 ms while it waits (`waitFor`), so a slower host is asked more often. A later series took that cause away: at a poll of 50, 250 and 1,000 ms the figure is the same (`OUTSIDE-explore-processor-ms-is-the-hosts`), so the rise is the host's and not the driver's.
- **The store's bytes move under load**, which they did not once in 20 idle runs. This is the figure that a bound on `index_upkeep` reads. Of the arm with Eidnara, by run (file, write-ahead log, the sum with the 65,536 bytes of the third file):

```
      7 fresh 1671168 5549704 7286408
      3 fresh 1683456 5121224 6870216
      3 aged 1785856 5636224 7487616
      2 aged 1785856 5965824 7817216
      2 aged 1789952 5257184 7112672
      2 aged 1794048 4841064 6700648
      1 aged 1830912 3646264 5542712
```

  The idle value of the fresh project (7,434,656) came up in none of the 10 runs, that of the aged one (7,487,616) in 3. The aged project's figure spans 5.54 to 7.82 MB: 26 percent below to 4 percent above the idle one. In run `b01` the store of the arm with memory on (5,542,712) reads smaller than that of the arm with memory off (6,062,072), which is one value in all 30 runs. `docs/evaluator.md` names the cause in a subordinate clause ("the write-ahead log with them, so a checkpoint ahead of that reading can move the figure"); what the series adds is when it bites: never on the idle host, in every run under load.
- **The order of two means on latency** is no longer safe in one run. From `bun outside-h334/spread-pairs.ts <the 10 runs>` (the difference inside each run; `wrong in one run` as in `OUTSIDE-explore-one-run-and-a-line`):

| age | figure | A | B | median A | median B | mean of A-B | sd of A-B | least A-B | greatest A-B | wrong in one run | runs needed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fresh | latency.p50 | none | keyed | 284.5 | 579.5 | -288.3 | 52.6 | -358 | -198 | 0/10 | 2 |
| fresh | latency.p50 | none | eidnara | 284.5 | 372.5 | -67.5 | 54.2 | -148 | -9 | 0/10 | 6 |
| fresh | latency.p50 | none | eidnara_off | 284.5 | 348.5 | -55.1 | 78.2 | -191 | 67 | 3/10 | 16 |
| fresh | latency.p50 | keyed | eidnara | 579.5 | 372.5 | 220.8 | 74.9 | 129 | 349 | 0/10 | 2 |
| fresh | latency.p50 | keyed | eidnara_off | 579.5 | 348.5 | 233.2 | 88.9 | 90 | 360 | 0/10 | 2 |
| fresh | latency.p50 | eidnara | eidnara_off | 372.5 | 348.5 | 12.4 | 105.2 | -180 | 136 | 4/10 | 566 |
| fresh | index_upkeep.store (the bound's figure) | eidnara | eidnara_off | 7286408 | 4464624 | 2696926.4 | 201039.8 | 2405592 | 2821784 | 0/10 | 2 |
| fresh | index_upkeep.processor_ms | eidnara | eidnara_off | 1785 | 1505 | 246.0 | 66.7 | 140 | 350 | 0/10 | 2 |
| aged | latency.p50 | none | keyed | 308.5 | 592 | -272.9 | 79.3 | -390 | -158 | 0/10 | 2 |
| aged | latency.p50 | none | eidnara | 308.5 | 365 | -76.1 | 95.0 | -210 | 50 | 2/10 | 13 |
| aged | latency.p50 | none | eidnara_off | 308.5 | 370.5 | -73.9 | 53.9 | -142 | 28 | 1/10 | 5 |
| aged | latency.p50 | keyed | eidnara | 592 | 365 | 196.8 | 94.5 | 29 | 358 | 0/10 | 2 |
| aged | latency.p50 | keyed | eidnara_off | 592 | 370.5 | 199.0 | 51.8 | 139 | 287 | 0/10 | 2 |
| aged | latency.p50 | eidnara | eidnara_off | 365 | 370.5 | 2.2 | 93.5 | -116 | 132 | 4/10 | 14182 |
| aged | index_upkeep.store (the bound's figure) | eidnara | eidnara_off | 7300144 | 6062072 | 1064591.2 | 684499.6 | -519360 | 1755144 | 1/10 | 4 |
| aged | index_upkeep.processor_ms | eidnara | eidnara_off | 1960 | 1550 | 389.0 | 75.2 | 290 | 480 | 0/10 | 2 |

  Under load a single run shows the harness alone slower than the harness with Eidnara installed in 3 of 10 runs of the fresh project, and a pair that one idle run always orders rightly (`none` against `eidnara`, aged) needs about 13.

**What a run should hold fixed and does not state:** the load of its host. The manifest states the build, the checkout, the inputs and the binaries, and nothing of the host: not its load at the start, its cores or its memory. Two runs of one commit whose latency or store bytes differ cannot be told from two hosts. What I would change: the manifest takes a line of the host (the count of cores that the run may use, the load average at its start and at its end), and a reader of `latency`, `processor_ms` and the store's bytes is told that they are of that host under that load. For the store's bytes, a reading behind a checkpoint (or behind the daemon's stop, where the log is folded into the file) would be one value where the reading at the last task is five.

**Limits.** One kind of load (processor alone, no memory or disk pressure), three runs at a time and the last one alone. The free memory was not changed: this seat has no means to bound it short of filling it, which the lead's bounds rule out.
