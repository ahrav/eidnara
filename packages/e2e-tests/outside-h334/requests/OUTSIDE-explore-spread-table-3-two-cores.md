OUTSIDE explore: the spread, table part 3: ten runs held to two cores, as the nearest thing to a host of another size

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). The run, the build (`origin/main` e35d9790b) and the host are those of part 1 (`OUTSIDE-explore-spread-table-1-idle`). I can reach no second host, so part 3 holds each run to two cores of this one with `taskset -c` (the driver, the harness, the daemon and every child inherit it): the series `c`, 10 runs, five at a time, each lane on two cores of its own, no two lanes under one shared cache (cores 0,1; 8,9; 16,17; 24,25; 32,33; the last-level cache is shared by eight cores, 0 to 7, 8 to 15 and so on), nothing changed in the run, from 12:27:13 to 12:31:20 UTC. It is one architecture and one kernel (Linux 6.12): what a host of another architecture does is not measured. Each run ended with status 0.

```
taskset -c 0,1 bun outside-h334/spread-run.ts --out /data/tsw/tmp/h334.KwXwTv/r/c01 --bodies <file>    # and so on, by launch-cd.sh
bun outside-h334/spread-across.ts idle=<the 20 runs a01..a20> two-cores=<the 10 runs c01..c42>
```

What the second command printed, whole (a cell is the one value of a series, or its median with the least and the greatest):

| arm | figure | idle | two-cores |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 64.5 (59 to 68) |
| fresh/none | latency.p95 | 70 (67 to 78) | 100 (74 to 110) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 118 (110 to 125) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 133.5 (130 to 164) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 77.5 (73 to 87) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 163.5 (155 to 208) |
| fresh/eidnara | index_upkeep.store.wal | 5685664 | 5685664 (5685664 to 5689784) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7434656 | 7434656 (7434656 to 7438776) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1120 (1100 to 1140) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 79.5 (74 to 93) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 165 (145 to 172) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 980 (970 to 1000) |
| aged/none | latency.p50 | 54 (51 to 62) | 65.5 (62 to 71) |
| aged/none | latency.p95 | 71 (65 to 75) | 96.5 (84 to 102) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 126.5 (122 to 134) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 147 (136 to 161) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 86.5 (72 to 102) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 171 (164 to 201) |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1789952 (1785856 to 1830912) |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 6629144 (3341384 to 6645624) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 8484632 (5237832 to 8501112) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1250 (1240 to 1270) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 87 (75 to 122) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 162 (152 to 224) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1020 (1010 to 1030) |

135 of 160 figures state one value in every run of every series and are left out.

What it says:

- **Equal on two cores too** (one value in all 30 runs): correctness, missed evidence, stale answers, duplicate actions, the misses by stage, calls, tokens in and out, the upkeep's tokens, the keyed log's bytes and the store's bytes of the arm with memory off.
- **Latency**: the harness alone and the keyed lookup are 15 to 24 percent slower in the median on two cores (56 to 64.5 ms, 102 to 126.5 ms); the arm with Eidnara stands where it stood (75 to 77.5 ms, 86 to 86.5 ms), and the arm with memory off is 2.5 and 10 ms slower, with a wider range (the aged project's 75 to 122 ms). So the difference between a means with Eidnara and the harness alone on latency is smaller on the small host than on the large one: 13 ms against 19 in the fresh project's medians (`eidnara` less `none`), 21 against 32 in the aged one. A bound on that difference is a bound for one size of host.
- **`processor_ms` is lower on two cores**, by 12 to 13 percent in all four arms with a daemon (1,280 to 1,120 ms; 1,430 to 1,250 ms), where it was 34 to 40 percent higher under load (part 2). A figure that a reader takes for what the product's daemon costs thus goes down by 140 to 180 ms with fewer cores and up by 385 to 530 ms with a busy host, where the two arms with a daemon differ by about 170 ms in the fresh project. A whole run is also shorter on two cores: 118 to 125 s against 154 to 157 s, because each session of each arm, the harness alone among them, takes about 1.9 s less (`fresh/none`, two sessions: 5.6 s against 9.3 s; `aged/none`, four sessions: 10.4 s against 17.9 s, by the times at which the records were written). I did not follow where a session's two seconds go on the many cores. The shorter wait is not what lowers `processor_ms`: a later series made the driver ask the daemon five times as often and a quarter as often, and the figure stayed (`OUTSIDE-explore-processor-ms-is-the-hosts`).
- **The store's bytes of the aged project's arm with Eidnara** take seven values in 10 runs, none of them the idle one (7,487,616): 8.35 to 8.50 MB in seven runs and 5.24 to 5.66 MB in three. By run (file, write-ahead log, the sum that a bound reads):

```
      1 aged	1785856	6501424	8352816
      2 aged	1789952	6629144	8484632
      3 aged	1789952	6633264	8488752
      1 aged	1789952	6645624	8501112
      1 aged	1814528	3782224	5662288
      1 aged	1830912	3341384	5237832
      1 aged	1830912	3444384	5340832
      8 fresh	1683456	5685664	7434656
      2 fresh	1683456	5689784	7438776
```

  In 3 of the 10 runs the store of the arm with memory on reads smaller than that of the arm with memory off (6,062,072 in every run).
- **`eidnara` against `eidnara_off` on the median latency**: the difference inside a run is below 0 in 5 of the 10 runs and above 0 in the other 5, in each project (-17 to +11 ms in the fresh one, -36 to +26 ms in the aged one): on two cores no single run and no ten say which of the two is slower.
- **The product's own calls differ**, though no score shows it: on two cores the capture reads the first turn of a later session in two model calls in 9 of 10 runs (once to three times a run), where it did so in 1 of 20 idle runs. `OUTSIDE-explore-first-turn-read-twice` has it.

**Which scores a single run carries across hosts:** the four of quality, the calls, the tokens and, with OpenCode in every run here, the upkeep's tokens (with Pi one run under load moved them: `OUTSIDE-explore-the-same-with-pi`). The store's bytes are one value only on one idle host of one size; latency and `processor_ms` on none.

**Limits.** Two cores of a 96-core machine are not a two-core machine: the memory, the disk and the kernel are the large host's, and five runs shared them. Ten runs.
