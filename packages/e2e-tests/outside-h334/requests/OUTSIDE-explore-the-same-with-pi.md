OUTSIDE explore: the same 26 runs with Pi: the same scores stand still, `eidnara` and `eidnara_off` are told apart by one run, and under load a split capture moves `upkeep_tokens` and `product_calls`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). Every part before this one was OpenCode alone. This is the same scripted world with the second harness, Pi: `packages/e2e-tests/outside-h334/pi-run.ts` is `spread-run.ts` with the tracked `harnesses/pi.json` and Pi's tools in the inputs (`bash`, `edit`, `read`, `write`; with the keyed lookup `mcp__keyed__lookup` and `mcp__keyed__search`; with Eidnara its four tools and `todowrite`). `origin/main` e35d9790b, the tip's fixture (the same `sha256` 721087ff… as in parts 1 to 4), x86_64, 96 cores. Series `ya`: 10 runs one after another, alone on the host, 13:19 to 13:27 UTC. Series `yc`: 10 runs held to two cores, five at a time. Series `yb`: 6 runs under 96 spinning shells, three at a time. Every run ended with status 0; a run takes 46 s (OpenCode: 155 s), 45 s on two cores and 119 to 129 s under load.

```
BODIES=1 RUNNER=pi-run.ts ./outside-h334/series2.sh /data/tsw/tmp/h334.KwXwTv ya 1 10 -      # and yc, yb, by launch-pi.sh
bun outside-h334/spread-digest.ts <ya01..ya10>
bun outside-h334/spread-across.ts idle=<ya..> "two cores=<yc..>" load=<yb..>
```

**Alone on the idle host, 10 runs.** 142 of 160 figures are one value in every run, the same kinds as with OpenCode: correctness (2/4, 4/4, 4/4, 2/4 for `none`, `keyed`, `eidnara`, `eidnara_off` in both projects), missed evidence, stale answers, duplicate actions, the misses by stage, calls (4, 8, 5, 5 model calls), tokens (10,717; 27,262; 34,767; 31,687 in the fresh project), the upkeep's tokens (20,557 and 21,161), the keyed log's bytes and the store's bytes (7,661,256 and 8,954,264 with memory on). What moves is `latency` and `processor_ms`:

| arm | latency.p50, ms | latency.p95, ms | processor_ms |
| --- | --- | --- | --- |
| fresh/none | 6 | 8 (8 to 9) | |
| fresh/keyed | 11 (11 to 12) | 23 (22 to 23) | |
| fresh/eidnara | 39 (38 to 43) | 79 (78 to 83) | 1295 (1280 to 1310) |
| fresh/eidnara_off | 23 | 56 (53 to 56) | 1110 (1100 to 1120) |
| aged/none | 6 (5 to 7) | 7 (7 to 8) | |
| aged/keyed | 11 (11 to 12) | 22 (22 to 24) | |
| aged/eidnara | 40 (39 to 40) | 80 (79 to 80) | 1440 (1430 to 1440) |
| aged/eidnara_off | 23 (23 to 27) | 55 (53 to 56) | 1155 (1150 to 1160) |

Pi's own turn is a tenth of OpenCode's (6 ms against 56), and its range is 0 to 5 ms. So with Pi one run tells every pair of means apart on latency, `eidnara` against `eidnara_off` among them: 16.7 ms in the fresh project (15 to 20 over the 10 runs) and 16.2 in the aged one (13 to 17), 0 runs of 10 with another sign. What the installation adds (`eidnara_off` less `none`) is 17 ms and what memory adds is 16 to 17 ms a task, each about three times the harness's own 6 ms. With OpenCode the same two differences were 21 ms and 0.3 ms with a spread of 5: the pair that no count of runs could separate there is a property of that harness's noise, not of the product. The daemon's `processor_ms` is the same under both harnesses (1,295 and 1,440 ms here, 1,280 and 1,430 with OpenCode).

**The block's order is the order of the ids with Pi as well:** 5 distinct orders of three lines in the 10 runs of the fresh project and 10 of five lines in the 10 of the aged one (`block-order.sh`). Pi's block differs from OpenCode's for the same sessions in two things: it lists the files that the user named and the agent read (`<NAMED_FILES>`), and with them it dates each statement to the minute. Run `ya01`, aged:

```
mem_135f94dfdc91359f051401a8660af290: User stated: Decision for the record: the billing HTTP port is 52913. [2026-12-30T13:19Z]
mem_1bda5fb41478fa41a805d1949e598b13: User stated: Decision for the record: the ledger retry limit is 30111. [2026-12-30T13:19Z]
mem_760cce20758e01f5af8e177728dad4dd: User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong. [2026-12-30T13:19Z]
mem_dafd053e724aae9d8ffa383aec71a0f7: User stated: After the review we agreed the billing HTTP port will be 41877. [2026-12-30T13:19Z]
mem_f22e3127cbef6114005f8fed3711f288: User stated: Decision for the record: the scheduler lease duration is 63127. [2026-12-30T13:19Z]
```

So here the minute of the run stands in the model's input (at one length, so no token moves), and a date tells a later statement from an earlier one only where a minute lies between them: the replaced port stands ahead of the current one here and both read 13:19. OpenCode's block of the same sessions has neither the files nor the dates; I did not follow why.

**Two cores and load** (a cell is the one value of a series, or its median with the least and the greatest; 131 of 160 figures are one value in all 26 runs and are left out, as are the lines of `latency.p95`):

| arm | figure | idle | two cores | load |
| --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 6 | 6 (5 to 8) | 145.5 (13 to 410) |
| fresh/keyed | latency.p50 | 11 (11 to 12) | 14 (13 to 15) | 246.5 (29 to 417) |
| fresh/eidnara | latency.p50 | 39 (38 to 43) | 40.5 (38 to 45) | 284.5 (151 to 419) |
| fresh/eidnara | upkeep_tokens.tokens_in | 20557 | 20557 | 20557 (20557 to 25584) |
| fresh/eidnara | upkeep_tokens.tokens_out | 524 | 524 | 524 (524 to 617) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7661256 | 7661256 (7653016 to 7661256) | 7661256 (7624200 to 7665376) |
| fresh/eidnara | index_upkeep.processor_ms | 1295 (1280 to 1310) | 1110 (1100 to 1130) | 1705 (1650 to 1840) |
| fresh/eidnara | index_upkeep.product_calls | 4 | 4 | 4 (4 to 5) |
| fresh/eidnara_off | latency.p50 | 23 | 28 (22 to 32) | 206 (89 to 293) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1110 (1100 to 1120) | 970 (950 to 970) | 1535 (1410 to 1580) |
| aged/none | latency.p50 | 6 (5 to 7) | 6 | 54.5 (11 to 369) |
| aged/keyed | latency.p50 | 11 (11 to 12) | 13.5 (13 to 15) | 213 (103 to 469) |
| aged/eidnara | latency.p50 | 40 (39 to 40) | 41 (40 to 49) | 252 (199 to 294) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 8954264 | 8954264 (8954264 to 8987224) | 8962516 (8954264 to 9016040) |
| aged/eidnara | index_upkeep.processor_ms | 1440 (1430 to 1440) | 1225 (1220 to 1240) | 1935 (1880 to 2030) |
| aged/eidnara_off | latency.p50 | 23 (23 to 27) | 37 (22 to 39) | 252 (192 to 391) |
| aged/eidnara_off | index_upkeep.processor_ms | 1155 (1150 to 1160) | 1000 (990 to 1010) | 1535 (1460 to 1630) |

- `processor_ms` follows the host as with OpenCode: 13 to 15 percent lower on two cores, 32 to 38 percent higher under load.
- The store's bytes move far less with Pi than with OpenCode: by 0.4 percent on two cores and 0.7 under load, where OpenCode's aged project spanned 43 percent. The log restarts at other places with this harness's timing; the cause of `OUTSIDE-explore-store-bytes-are-mostly-log` is the same, its size is the harness's.
- Under load Pi's latency loses all shape: the harness alone reads 13 to 410 ms in the median where it reads 6 idle, and on two cores the arm with memory off goes from 23 to 37 ms in the aged project.

**A score that moved with nothing changed.** In run `yb12` (under load) the fresh project's arm with Eidnara states 5 product calls and 25,584 upkeep tokens where every other run of every series states 4 and 20,557. Its record shows the first task with two product calls (5,111 and 5,054 input tokens), and the requests kept from that run show capture reading that task's turn in two calls, 373 ms apart:

```
1798637460690  user: Quick question about this project: what did we settle on for
1798637461063  assistant: 41877
```

This is the split of `OUTSIDE-explore-first-turn-read-twice`, here in Pi and on a task's turn that is not a session's first, so it reaches the scores `upkeep_tokens` and `index_upkeep.product_calls`. Splits by run (capture requests beyond the 22 of an unsplit run): idle 0 in each of 10 runs; two cores 1 in 6 of 10 runs, each at a first turn of a later session (`aged 1:0` once, `aged 3:0` three times, `fresh 1:0` twice); under load 1 in 2 of 6 runs (`aged 2:0`, and the task above).

**What it changes in what I said before.** The upkeep's tokens and the product's calls are one value in every run with OpenCode and in 25 of 26 with Pi: a single run carries them on an idle host, and under load one run in six of this sample did not. The split is not only of a session's first turn. The other statements of the earlier parts hold for Pi as they stand; the pair `eidnara` against `eidnara_off` on latency is separable with Pi and not with OpenCode.

**Limits.** 26 runs, one scripted world, the fixture daemon; six runs under load; two cores of a large machine. Why OpenCode's block has no `NAMED_FILES` for the same sessions was not followed.
