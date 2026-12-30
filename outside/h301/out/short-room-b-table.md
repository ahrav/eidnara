
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 4203 (26%) | 47/39 | 58/25 | 52/33 | 4916, 5238, 4985 | 6, fold (3t, 2r) | mark | 11, block 29 to 0 | notice (memory does not fit) | 0 (1) | 0 | 1 (12) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4203 (13%) | 32/59 | 45/46 | 40/53 | 5318, 7760, 7805 | 16, fold (5t, 7r) | mark | 68, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4201 (7%) | 32/59 | 24/71 | 36/59 | 5314, 7517, 12.3k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 40/56 | 5318, 10.1k, 14.1k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4204 (2%) | 32/59 | 16/81 | 23/75 | 5317, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 5885 (37%) | - | - | - | -, -, - | 4, fold (2t, 2r) | error (prompt too long) | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 5887 (18%) | 33/29 | 43/22 | 38/31 | 6681, 9189, 9519 | 8, fold (3t, 2r) | nothing | 72, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5888 (9%) | 27/44 | 42/25 | 34/46 | 7009, 9766, 13.2k | 22, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 28/53 | 28/59 | 6999, 11.6k, 16.9k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 31/49 | 17/75 | 6998, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 9991 | 1469 | 5140 | 3383 | 51% | 34% | 4 | 3.4 | 29 | 68 | 12 | 247 | 11843 (74%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17947 | 1453 | 7011 | 9483 | 39% | 53% | 11.3 | 9.3 | 29 | 35 | 0 | 229 | 23296 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 29805 | 1457 | 8221 | 20127 | 28% | 68% | 28.5 | 17.9 | 29 | 7 | 1 | 231 | 47291 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43524 | 1453 | 9608 | 32463 | 22% | 75% | 39.9 | 29.9 | 29 | 4 | 0 | 229 | 80666 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45680 | 1452 | 9896 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 83640 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 2 | 14811 | 7552 | 5893 | 1366 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 12 | 17467 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 21645 | 7551 | 8620 | 5474 | 40% | 25% | 5.8 | 4.4 | 29 | 43 | 0 | 224 | 25344 (79%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33478 | 7550 | 10375 | 15552 | 31% | 46% | 16.9 | 12.4 | 29 | 23 | 0 | 230 | 42274 (66%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 48728 | 7552 | 11645 | 29531 | 24% | 61% | 38 | 22.2 | 29 | 6 | 0 | 230 | 82735 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56659 | 7551 | 11899 | 37209 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104144 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 10 | 10446 | 1454 | 4076 | 4916 | 2591 | 198 | 1392 | 471 | 36 | 227 | 1
16000 | all | 50 | 9031 | 1547 | 2246 | 5238 | 2591 | 198 | 1392 | 805 | 33 | 219 | 0
16000 | all | 100 | 9601 | 1454 | 3162 | 4985 | 2591 | 198 | 1392 | 770 | 24 | 0 | 10
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16553 | 1453 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
32000 | all | 50 | 17095 | 1453 | 7882 | 7760 | 2591 | 198 | 1392 | 2434 | 75 | 1060 | 10
32000 | all | 100 | 19615 | 1453 | 10357 | 7805 | 2591 | 198 | 1392 | 2547 | 108 | 959 | 10
64000 | all | 1 | 5728 | 1454 | 73 | 4201 | 2591 | 196 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16550 | 1454 | 9782 | 5314 | 2591 | 196 | 1392 | 9 | 96 | 1020 | 10
64000 | all | 50 | 30768 | 1454 | 21797 | 7517 | 2591 | 196 | 1392 | 879 | 273 | 2176 | 10
64000 | all | 100 | 33647 | 1454 | 19923 | 12270 | 2591 | 196 | 1392 | 2800 | 378 | 4903 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16553 | 1453 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
128000 | all | 50 | 61609 | 1453 | 50038 | 10118 | 2591 | 198 | 1392 | 9 | 603 | 5315 | 10
128000 | all | 100 | 35643 | 1453 | 20066 | 14124 | 2591 | 198 | 1392 | 4441 | 381 | 5111 | 10
200000 | all | 1 | 5729 | 1452 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16551 | 1452 | 9782 | 5317 | 2591 | 199 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61599 | 1452 | 50038 | 10109 | 2591 | 199 | 1392 | 9 | 603 | 5305 | 10
200000 | all | 100 | 66001 | 1452 | 49383 | 15166 | 2591 | 199 | 1392 | 2869 | 702 | 7403 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 13510 | 7552 | 73 | 5885 | 2281 | 2190 | 1392 | 9 | 3 | 0 | 10
32000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 20059 | 7551 | 5827 | 6681 | 2281 | 2192 | 1392 | 531 | 48 | 227 | 10
32000 | all | 50 | 21327 | 7551 | 4587 | 9189 | 2281 | 2192 | 1392 | 3054 | 39 | 221 | 10
32000 | all | 100 | 24794 | 7551 | 7724 | 9519 | 2281 | 2192 | 1392 | 2691 | 51 | 911 | 1
64000 | all | 1 | 13511 | 7550 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26093 | 7550 | 11534 | 7009 | 2281 | 2193 | 1392 | 9 | 96 | 1028 | 10
64000 | all | 50 | 23083 | 7550 | 5767 | 9766 | 2281 | 2193 | 1392 | 3613 | 48 | 229 | 10
64000 | all | 100 | 38416 | 7550 | 17706 | 13160 | 2281 | 2193 | 1392 | 4835 | 264 | 2194 | 1
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26085 | 7552 | 11534 | 6999 | 2281 | 2191 | 1392 | 9 | 96 | 1020 | 10
128000 | all | 50 | 40850 | 7552 | 21664 | 11634 | 2281 | 2191 | 1392 | 1043 | 426 | 4291 | 10
128000 | all | 100 | 60083 | 7552 | 35622 | 16909 | 2281 | 2191 | 1392 | 4672 | 600 | 5763 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26083 | 7551 | 11534 | 6998 | 2281 | 2192 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 37698 | 7551 | 18384 | 11763 | 2281 | 2192 | 1392 | 2315 | 288 | 3285 | 10
200000 | all | 100 | 104144 | 7551 | 78508 | 18085 | 2281 | 2192 | 1392 | 2315 | 930 | 8965 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 5 (none).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 100 (1 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 2, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 2 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 2 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
