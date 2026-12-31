OUTSIDE explore: the result table, part 1 of 2: the gateway's Find over dead rows, at the tip

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d. The bet's table, road by kind of dead row by count, in two parts. This part: the road of the portable gateway's Find, at the tip. Part 2 (`OUTSIDE-explore-table-2`): the same road under the prototype, the ranked route in the window behind a retirement, the search of a standard installation under stale marks, the gateway's Find under stale marks, and the roads I read and did not run.

**What the cells say.** On this road every cell is full: at 0 to 800,000 dead rows beside eight live memories (a ratio of up to 100,000 to one), under versions 1 and 2, a Find of the live memories' word returned the eight live ones and no dead one, with `complete`, at limit 8 and at limit 16; a Find of a word that no row holds returned nothing, with `complete`. So on this road the bet's expectation did not hold, and the runs speak for the statement: a correction and a retirement reach every answer. What grows is the time (finding `OUTSIDE-explore-dead-rows-in-every-find`).

**How it was run.** `crates/daemon/tests/portable_gateway/h469_dead_rows.rs` on the branch `eid-outside/eid-1/outside-h469-fields`, release builds, the tree's fixture daemon (`direct_host_fixture`) and the gateway library's `Gateway::find` on the real clock, the workspace `ws-alpha`, eight live memories `liveterm record <n> version 1` as the oldest rows. A kind a process, cumulative stages, 21 Finds a question at a stage (the first by itself, the median of the other 20):

`EIDNARA_DIRECT_HOST_FIXTURE_BIN=target/release/examples/direct_host_fixture H469_KIND=<kind> H469_STAGES=<counts> [H469_VERSION=2] cargo test --release --locked -p daemon --test portable_gateway h469_dead_rows_table -- --ignored --nocapture`

- `retired`: records that hold the word, written 250 a commit and retired 250 a commit.
- `foreign`: the same with a text that holds no word of either query.
- `corr`: one commit a revision that supersedes all eight live memories, so 8 dead rows a commit and `rows made / 8` corrections of each live memory; the eight heads stay the live ones.
- `filler`: live records that hold no word, the control (they are no dead rows).
- `term-8`, `term-16`: a Find of `liveterm` with limit 8 and 16; `absent-8`: a Find of `absentterm`; `page`: the first page of `kernel.read` on the explicit-search surface through a plugin's route.
- A run's name ends in `-v2` where the binding is of version 2.

| run | rows made | term-8 results | term-16 results | absent-8 results | term-8 first ms | term-8 median ms | term-16 median ms | absent-8 median ms | page median ms |
|---|---|---|---|---|---|---|---|---|---|
| tip-retired-b | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.113 | 0.822 | 0.807 | 0.139 | 0.237 |
| tip-retired-b | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.292 | 0.840 | 0.826 | 0.145 | 0.245 |
| tip-retired-b | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.582 | 0.856 | 0.845 | 0.157 | 0.256 |
| tip-retired-b | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.248 | 1.033 | 0.995 | 0.288 | 0.316 |
| tip-retired-b | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.733 | 2.245 | 2.204 | 1.462 | 0.966 |
| tip-retired-b | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 29.358 | 20.522 | 20.474 | 19.420 | 4.415 |
| tip-retired-b | 800000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 259.302 | 203.072 | 203.452 | 201.428 | 40.978 |
| tip-foreign-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.347 | 0.814 | 0.798 | 0.137 | 0.227 |
| tip-foreign-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.535 | 0.820 | 0.810 | 0.141 | 0.226 |
| tip-foreign-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.626 | 0.842 | 0.846 | 0.157 | 0.236 |
| tip-foreign-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.374 | 1.000 | 0.980 | 0.283 | 0.335 |
| tip-foreign-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.653 | 2.254 | 2.218 | 1.473 | 1.022 |
| tip-foreign-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 31.780 | 22.427 | 22.339 | 21.428 | 4.649 |
| tip-corr-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.424 | 0.851 | 0.817 | 0.137 | 0.237 |
| tip-corr-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.395 | 0.855 | 0.823 | 0.146 | 0.236 |
| tip-corr-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.064 | 0.913 | 0.878 | 0.157 | 0.264 |
| tip-corr-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.328 | 1.069 | 1.012 | 0.267 | 0.338 |
| tip-corr-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 26.466 | 2.649 | 2.644 | 1.742 | 0.984 |
| tip-corr-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 252.842 | 20.465 | 20.266 | 18.102 | 4.261 |
| tip-filler-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.025 | 0.828 | 0.817 | 0.142 | 0.228 |
| tip-filler-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.483 | 0.845 | 0.824 | 0.157 | 0.277 |
| tip-filler-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.576 | 0.922 | 0.907 | 0.211 | 0.819 |
| tip-filler-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.998 | 1.341 | 1.337 | 0.612 | 5.945 |
| tip-filler-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 14.156 | 6.195 | 6.137 | 5.240 | 52.241 |
| tip-filler-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 130.151 | 66.644 | 66.798 | 63.860 | 56.872 |
| tip-retired-v2 | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.358 | 0.828 | 0.815 | 0.141 | 0.231 |
| tip-retired-v2 | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.380 | 0.862 | 0.843 | 0.146 | 0.245 |
| tip-retired-v2 | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.562 | 0.900 | 0.866 | 0.157 | 0.255 |
| tip-retired-v2 | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.224 | 1.036 | 1.010 | 0.286 | 0.340 |
| tip-retired-v2 | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.681 | 2.265 | 2.238 | 1.462 | 0.972 |
| tip-retired-v2 | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 29.107 | 19.582 | 19.356 | 17.875 | 4.381 |
| tip-corr-v2 | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.167 | 0.834 | 0.800 | 0.139 | 0.248 |
| tip-corr-v2 | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.547 | 0.840 | 0.838 | 0.144 | 0.243 |
| tip-corr-v2 | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.877 | 0.891 | 0.883 | 0.158 | 0.246 |
| tip-corr-v2 | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.374 | 1.025 | 1.009 | 0.272 | 0.312 |
| tip-corr-v2 | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 26.132 | 2.646 | 2.591 | 1.756 | 0.980 |

**Limits.** One host, one run a line but for `retired` (three runs at 0, 80,000 and 800,000: `tip-retired-b`, `-c`, `-d`, whose medians at 800,000 are 203.07, 204.81 and 205.36 ms for `term-8`). The store is the fixture daemon's, the dead rows are of the memory domain in the binding's own scope, and their texts are about 40 bytes. Hidden and expired records were not run here: the conformance cases and the tree's `matching` tests hold them, and ticket #2623 holds the expired one on the ranked road. Memories marked stale, which are live rows, stand in part 2. The lines of every run stand under `outside/h469/runs/` on the branch.
