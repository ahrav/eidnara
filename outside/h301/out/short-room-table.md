
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 4202 (26%) | 47/39 | 58/25 | 53/32 | 4915, 5243, 5102 | 6, fold (3t, 2r) | mark | 11, block 29 to 0 | notice (memory does not fit) | 1 (1) | 0 | 1 (12) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4203 (13%) | 32/59 | 44/48 | 40/53 | 5322, 7652, 7805 | 16, fold (5t, 7r) | mark | 62, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 24/71 | 37/59 | 5318, 7529, 12.3k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 40/56 | 5318, 10.1k, 14.1k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5318, 10.1k, 15.1k | 70, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 5886 (37%) | - | - | - | -, -, - | 4, fold (3t, 2r) | error (prompt too long) | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 5889 (18%) | 33/29 | 47/14 | 42/21 | 6699, 9024, 8757 | 8, fold (3t, 2r) | nothing | 55, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5889 (9%) | 27/44 | 32/47 | 34/46 | 6998, 11.3k, 13.2k | 22, fold (5t, 15r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 28/53 | 28/59 | 6990, 11.6k, 16.9k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 31/49 | 17/75 | 7013, 11.8k, 18.2k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 98 | 9932 | 1466 | 5174 | 3293 | 52% | 33% | 4 | 3.2 | 28.7 | 67 | 16 | 242 | 11845 (74%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 18042 | 1453 | 7004 | 9584 | 39% | 53% | 11.3 | 9.4 | 29 | 35 | 0 | 229 | 23302 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 29823 | 1457 | 8239 | 20127 | 28% | 67% | 28.5 | 17.9 | 29 | 7 | 1 | 231 | 47298 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43508 | 1453 | 9593 | 32463 | 22% | 75% | 39.9 | 29.9 | 29 | 4 | 0 | 229 | 80624 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 46201 | 1452 | 9899 | 34851 | 21% | 75% | 40.3 | 32.8 | 29 | 1 | 0 | 229 | 83671 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 2 | 14815 | 7552 | 5894 | 1369 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 12 | 17474 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 21786 | 7551 | 8654 | 5581 | 40% | 26% | 5.6 | 4.7 | 29 | 43 | 0 | 223 | 24683 (77%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33739 | 7550 | 10599 | 15590 | 31% | 46% | 21 | 11.7 | 29 | 23 | 0 | 230 | 42304 (66%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 48772 | 7552 | 11645 | 29575 | 24% | 61% | 38 | 22.2 | 29 | 6 | 0 | 230 | 82822 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56757 | 7551 | 11938 | 37268 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104342 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 5729 | 1454 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
16000 | all | 10 | 10445 | 1454 | 4076 | 4915 | 2591 | 197 | 1392 | 471 | 36 | 227 | 1
16000 | all | 50 | 9036 | 1547 | 2246 | 5243 | 2591 | 197 | 1392 | 805 | 33 | 225 | 0
16000 | all | 100 | 9668 | 1454 | 3112 | 5102 | 2591 | 197 | 1392 | 900 | 21 | 0 | 1
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16557 | 1453 | 9782 | 5322 | 2591 | 198 | 1392 | 9 | 96 | 1026 | 10
32000 | all | 50 | 17474 | 1453 | 8369 | 7652 | 2591 | 198 | 1392 | 2333 | 75 | 1062 | 1
32000 | all | 100 | 19615 | 1453 | 10357 | 7805 | 2591 | 198 | 1392 | 2547 | 108 | 959 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 30780 | 1454 | 21797 | 7529 | 2591 | 198 | 1392 | 879 | 273 | 2186 | 10
64000 | all | 100 | 33698 | 1454 | 19923 | 12321 | 2591 | 198 | 1392 | 2800 | 378 | 4952 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16553 | 1453 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
128000 | all | 50 | 61597 | 1453 | 50038 | 10106 | 2591 | 198 | 1392 | 9 | 603 | 5303 | 10
128000 | all | 100 | 35613 | 1453 | 20066 | 14094 | 2591 | 198 | 1392 | 4441 | 381 | 5081 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16552 | 1452 | 9782 | 5318 | 2591 | 200 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61596 | 1452 | 50038 | 10106 | 2591 | 200 | 1392 | 9 | 603 | 5301 | 10
200000 | all | 100 | 65956 | 1452 | 49383 | 15121 | 2591 | 200 | 1392 | 2869 | 702 | 7357 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 13513 | 7551 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
32000 | all | 1 | 13513 | 7551 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 20097 | 7551 | 5847 | 6699 | 2281 | 2194 | 1392 | 541 | 48 | 233 | 10
32000 | all | 50 | 19245 | 7551 | 2670 | 9024 | 2281 | 2194 | 1392 | 3082 | 24 | 50 | 1
32000 | all | 100 | 20673 | 7551 | 4365 | 8757 | 2281 | 2194 | 1392 | 2865 | 24 | 0 | 1
64000 | all | 1 | 13512 | 7550 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26102 | 7550 | 11554 | 6998 | 2281 | 2194 | 1392 | 9 | 96 | 1016 | 10
64000 | all | 50 | 35654 | 7550 | 16766 | 11338 | 2281 | 2194 | 1392 | 3159 | 234 | 2068 | 10
64000 | all | 100 | 38454 | 7550 | 17735 | 13169 | 2281 | 2194 | 1392 | 4857 | 264 | 2180 | 1
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26096 | 7552 | 11554 | 6990 | 2281 | 2192 | 1392 | 9 | 96 | 1010 | 10
128000 | all | 50 | 40873 | 7552 | 21692 | 11629 | 2281 | 2192 | 1392 | 1053 | 426 | 4275 | 10
128000 | all | 100 | 60170 | 7552 | 35672 | 16946 | 2281 | 2192 | 1392 | 4717 | 600 | 5754 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26118 | 7551 | 11554 | 7013 | 2281 | 2193 | 1392 | 9 | 96 | 1032 | 10
200000 | all | 50 | 37764 | 7551 | 18410 | 11803 | 2281 | 2193 | 1392 | 2337 | 288 | 3302 | 10
200000 | all | 100 | 104342 | 7551 | 78634 | 18157 | 2281 | 2193 | 1392 | 2337 | 930 | 9014 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 98 against 100).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 1 of 98 (1 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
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
