OUTSIDE explore: the spread, table part 4: one thing changed at a time; the tokens and the keyed log follow the length of the output directory's path, the order of the arms moves nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). The run, the build (`origin/main` e35d9790b) and the host are those of part 1 (`OUTSIDE-explore-spread-table-1-idle`). Part 4 changes one thing that the run does not claim to hold fixed and leaves the rest. Its runs were made several at a time, each lane held to eleven cores of its own with `taskset`, so each change stands beside a control made the same way at the same time (`lane, 31 bytes`: `d01` to `d03` and `v02`, nothing changed). 12:27 to 12:44 UTC; every run ended with status 0.

**1. The length of the output directory's path.** `--out` of 24 bytes (`/data/tsw/tmp/hegE/r/s01`), of 31 (the control) and of 47 (`/data/tsw/tmp/h334.KwXwTv/r/long-path-pad-xx-01`), the longest that `compare.ts` takes (`MAX_DIR_BYTES`), three runs each. **2. The order of the arms**: `--means eidnara_off,eidnara,keyed,none` against the usual order, three runs each.

```
bun outside-h334/spread-across.ts "idle, 31 bytes=<a01..a20>" "lane, 31 bytes=<d01..d03,v02>" "lane, means reversed=<r01..r03>" "lane, 24 bytes=<s01..s03>" "lane, 47 bytes=<long-path-pad-xx-01..03>"
```

What it printed, without the lines of `latency` and `processor_ms` (they follow below):

| arm | figure | idle, 31 bytes | lane, 31 bytes | lane, means reversed | lane, 24 bytes | lane, 47 bytes |
| --- | --- | --- | --- | --- | --- | --- |
| fresh/none | tokens.tokens_in | 54853 | 54853 | 54853 | 54829 | 54905 |
| fresh/keyed | tokens.tokens_in | 115522 | 115522 | 115522 | 115475 | 115629 |
| fresh/keyed | index_upkeep.log.bytes | 1880 | 1880 | 1880 | 1866 | 1912 |
| fresh/eidnara | tokens.tokens_in | 89390 | 89390 | 89390 | 89366 | 89443 |
| fresh/eidnara_off | tokens.tokens_in | 87904 | 87904 | 87904 | 87877 | 87964 |
| aged/none | tokens.tokens_in | 54849 | 54849 | 54849 | 54825 | 54903 |
| aged/keyed | tokens.tokens_in | 115868 | 115868 | 115868 | 115823 | 115976 |
| aged/keyed | index_upkeep.log.bytes | 3076 | 3076 | 3076 | 3034 | 3172 |
| aged/eidnara | tokens.tokens_in | 89977 | 89977 | 89977 | 89953 | 90030 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 (1785856 to 1794048) | 1785856 (1785856 to 1794048) | 1789952 (1785856 to 1794048) | 1794048 |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 4927584 (4841064 to 5636224) | 5636224 (4841064 to 5636224) | 5183024 (4841064 to 5541464) | 4841064 (4841064 to 5096504) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 6787168 (6700648 to 7487616) | 7487616 (6700648 to 7487616) | 7038512 (6700648 to 7392856) | 6700648 (6700648 to 6956088) |
| aged/eidnara_off | tokens.tokens_in | 87899 | 87899 | 87899 | 87874 | 87959 |

127 of 160 figures state one value in every run of every series.

**The tokens follow the path.** `tokens_in` of every arm is one value at one length of the path and another at another: for 23 bytes more of path (24 to 47) the harness alone states 76 tokens more, the keyed arm 154, the arm with Eidnara 77, the arm with memory off 87. The cause stands in every request of the agent: OpenCode's system text names the arm's working directory twice,

```
  Working directory: /data/tsw/tmp/h334.KwXwTv/r/v01/arms/0-fresh-none/work
  Workspace root folder: /data/tsw/tmp/h334.KwXwTv/r/v01/arms/0-fresh-none/work
  Is directory a git repo: yes
  Platform: linux
  Today's date: Wed Dec 30 2026
```

and the scripted model states a request's input tokens as its bytes over 2.4 (`estimateTokens`). A request holds the run's directory twice, and one request of the arm with memory off three times (counted with `jq` over the requests kept from run `v02`: 4, 8, 5 and 4+1 requests an arm). So a byte of path is 3.3 tokens for the harness alone (4 requests by 2 over 2.4), 6.7 for `keyed` (8 requests), 3.3 for `eidnara` (one of its five requests is the search's, which the test's model answers with a fixed count) and 3.75 for `eidnara_off`, which is what the table shows. The difference of two means moves with it: `keyed` less `none` is 60,646 tokens at 24 bytes and 60,724 at 47. The means' own names stand in the same path (`0-fresh-none`, `0-fresh-eidnara_off`), so about 25 of the 33,051 tokens by which `eidnara_off` exceeds `none` are the seven letters by which its name is longer. With a live model the path is tokens of the provider's count in the same places.

**The keyed log's bytes follow the path too.** `index_upkeep.log.bytes`, the figure that a bound on the keyed arm's upkeep reads, is 1,866, 1,880 and 1,912 bytes in the fresh project and 3,034, 3,076 and 3,172 in the aged one: 2 and 6 bytes a byte of path: the path stands in the log twice for each turn of history that read a file, and the fresh project has one such turn and the aged one three.

**The date** stands in every request of the agent beside the path. A date one character shorter (a day of the month below 10) takes one byte from each request, 2 to 3 tokens an arm by the same arithmetic. I did not change the clock, so this is derived and not run. **The hour** stands in no request: the 20 idle runs span 11:12 to 12:05 UTC and state one value on every figure that is no time, and so do the lanes up to 12:44.

**The order of the arms moves nothing.** With the means reversed every figure that is no time is the value of the usual order. The first three reversed runs stood 5 to 11 percent above their control in `processor_ms` (1,210 against 1,140 ms in `fresh/eidnara`), which looked like an effect of the order; a crossover took it away. Two lanes of eleven cores, each running both orders one after another (`op01`, `or01`, `op02` on cores 0 to 10; `or11`, `op11`, `or12` on cores 16 to 26):

```
op01 fresh/eidnara 1130; fresh/eidnara_off 990; aged/eidnara 1260; aged/eidnara_off 1020
op02 fresh/eidnara 1120; fresh/eidnara_off 970; aged/eidnara 1260; aged/eidnara_off 1010
op11 fresh/eidnara 1120; fresh/eidnara_off 980; aged/eidnara 1240; aged/eidnara_off 1010
or01 fresh/eidnara 1120; fresh/eidnara_off 980; aged/eidnara 1250; aged/eidnara_off 1020
or11 fresh/eidnara 1140; fresh/eidnara_off 980; aged/eidnara 1250; aged/eidnara_off 1040
or12 fresh/eidnara 1110; fresh/eidnara_off 970; aged/eidnara 1250; aged/eidnara_off 1010
```

(`op` the usual order, `or` reversed; the daemon's `processor_ms`.) The median latencies of the two orders lie inside each other's ranges as well. What the first three runs showed was their lane: which cores a run has and what runs beside it.

**What runs beside a run moves three scores.** The control lanes changed nothing in the run, only that other runs were made on other cores at the same time and that each run had eleven cores:

| arm | figure | idle, 31 bytes (20 runs, alone on 96 cores) | lane, 31 bytes (4 runs, eleven cores, nine other lanes) |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 51 (49 to 52) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 91 (90 to 92) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 73.5 (72 to 78) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1140 (1130 to 1150) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 72.5 (68 to 79) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 1000 (980 to 1070) |
| aged/none | latency.p50 | 54 (51 to 62) | 50 (48 to 51) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 95 (92 to 100) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 80.5 (76 to 86) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1280 (1260 to 1320) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 68.5 (68 to 72) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1045 (1020 to 1100) |

Held to eleven cores a run is a little faster than free on 96 (the median latency 2 to 11 percent lower) and its daemon uses about a tenth less processor time, and the store's bytes of the aged project's arm with Eidnara, one value in 20 runs alone, take two or more values in every lane (first table). So the three scores that part 2 found to move under load move already with which cores a run has and with a neighbour on the same host.

**Not changed: the free memory.** This seat has no means to bound a run's memory short of filling the host's, which the lead's bounds rule out. It stays open.

**What I would change.** (1) Give every run's arms a working directory whose path has one length whatever `--out` and whatever the means are called (a fixed-width name under a directory of fixed depth, or a link of one length), or state the length of `--out` in the manifest beside the inputs; then `tokens` and the keyed log's bytes are of the workflow and not of where the operator put the run. (2) State the host in the manifest, as part 2 says. Neither is built here; the table is what stands behind them.

**Limits.** Three runs a change (four in the control), in lanes that are not alone on the host; the scripted model's token estimate, not a provider's count.
