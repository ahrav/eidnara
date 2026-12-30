
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 2002 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2004 (13%) | 32/53 | 39/48 | 31/47 | 3099, 4137, 2050 | 6, drop (3t, 2r) | mark | 20, summary | mark | 100 (0) | 0 | 1 (5) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 2575 (8%) | 25/66 | 39/48 | 34/56 | 3686, 4622, 5164 | 16, fold (3t, 7r) | mark | 20, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4204 (7%) | 32/59 | 27/68 | 42/53 | 5325, 8768, 12.1k | 38, harness (19t, 19r) | mark | 76, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4205 (3%) | 32/59 | 16/81 | 39/59 | 5322, 10.1k, 19.4k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4204 (2%) | 32/59 | 16/81 | 32/66 | 5313, 10.1k, 23.5k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 3153 (39%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 35/17 | - | - | 5523, -, - | 7, fold (2t, 4r) | error (prompt too long) | none | - | 7 (0) | 8 | 4096 (0) | dead: 7 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 3153 (10%) | 23/36 | 28/32 | 21/33 | 4255, 5220, 3444 | 7, fold (3t, 2r) | nothing | 7, summary | nothing | 100 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4547 (7%) | 23/47 | 28/49 | 29/49 | 5660, 9660, 9738 | 19, fold (3t, 7r) | nothing | 33, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 34/49 | 29/61 | 7008, 14.9k, 21.2k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 41/42 | 24/69 | 6995, 17.7k, 27.7k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 5 | 16 | 7009 (88%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8258 | 1454 | 2902 | 3902 | 35% | 47% | 3.5 | 3.8 | 0 | 48 | 5 | 225 | 10835 (68%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15237 | 1453 | 4614 | 9170 | 30% | 60% | 9.2 | 9.1 | 10 | 39 | 0 | 229 | 21662 (68%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28382 | 1457 | 9191 | 17733 | 32% | 62% | 24.3 | 16 | 29 | 11 | 1 | 231 | 47314 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 42964 | 1453 | 11930 | 29580 | 28% | 69% | 38.3 | 26.8 | 29 | 4 | 0 | 229 | 78527 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 47838 | 1452 | 12080 | 34305 | 25% | 72% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 82878 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 11081 (139%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 7 | 14278 | 7552 | 3923 | 2804 | 27% | 20% | 2.9 | 2.6 | 0 | 5 | 0 | 28 | 17965 (112%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 17541 | 7551 | 4448 | 5543 | 25% | 32% | 4.3 | 4.8 | 0 | 52 | 0 | 225 | 19988 (62%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 29739 | 7550 | 8074 | 14114 | 27% | 47% | 14.8 | 11.3 | 29 | 29 | 0 | 230 | 38094 (60%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49954 | 7552 | 13748 | 28654 | 28% | 57% | 36.9 | 21.6 | 29 | 7 | 0 | 230 | 79133 (62%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 60980 | 7551 | 16189 | 37240 | 27% | 61% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 113859 (57%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 4101 | 1453 | 73 | 2575 | 1785 | 199 | 569 | 9 | 3 | 0 | 10
8000 | all | 1 | 3530 | 1455 | 73 | 2002 | 1785 | 196 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 3531 | 1454 | 73 | 2004 | 1785 | 198 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 9634 | 1454 | 5081 | 3099 | 1785 | 198 | 0 | 37 | 54 | 1016 | 9
16000 | all | 50 | 10695 | 1454 | 5104 | 4137 | 1785 | 198 | 0 | 37 | 54 | 2054 | 9
16000 | all | 100 | 6630 | 1454 | 3126 | 2050 | 1785 | 198 | 0 | 37 | 21 | 0 | 9
32000 | all | 1 | 4101 | 1453 | 73 | 2575 | 1785 | 199 | 569 | 9 | 3 | 0 | 10
32000 | all | 10 | 14921 | 1453 | 9782 | 3686 | 1785 | 199 | 569 | 9 | 96 | 1018 | 10
32000 | all | 50 | 11725 | 1453 | 5650 | 4622 | 1785 | 199 | 569 | 37 | 60 | 1962 | 10
32000 | all | 100 | 15055 | 1453 | 8438 | 5164 | 1785 | 199 | 569 | 665 | 96 | 1840 | 10
64000 | all | 1 | 5731 | 1454 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16561 | 1454 | 9782 | 5325 | 2591 | 199 | 1392 | 9 | 96 | 1028 | 10
64000 | all | 50 | 32019 | 1454 | 21797 | 8768 | 2591 | 199 | 1392 | 1177 | 273 | 3126 | 10
64000 | all | 100 | 29139 | 1454 | 15583 | 12102 | 2591 | 199 | 1392 | 1744 | 276 | 5890 | 10
128000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16557 | 1453 | 9782 | 5322 | 2591 | 200 | 1392 | 9 | 96 | 1024 | 10
128000 | all | 50 | 61609 | 1453 | 50038 | 10118 | 2591 | 200 | 1392 | 9 | 603 | 5313 | 10
128000 | all | 100 | 50306 | 1453 | 29435 | 19418 | 2591 | 200 | 1392 | 4640 | 489 | 10096 | 10
200000 | all | 1 | 5729 | 1452 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16547 | 1452 | 9782 | 5313 | 2591 | 199 | 1392 | 9 | 96 | 1016 | 10
200000 | all | 50 | 61593 | 1452 | 50038 | 10103 | 2591 | 199 | 1392 | 9 | 603 | 5299 | 10
200000 | all | 100 | 74235 | 1452 | 49302 | 23481 | 2591 | 199 | 1392 | 8151 | 783 | 10355 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
8000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15703 | 7552 | 2628 | 5523 | 1475 | 1655 | 0 | 2133 | 30 | 221 | 9
32000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
32000 | all | 10 | 18494 | 7551 | 6688 | 4255 | 1475 | 1657 | 0 | 37 | 57 | 1020 | 9
32000 | all | 50 | 18688 | 7551 | 5917 | 5220 | 1475 | 1657 | 0 | 37 | 54 | 1988 | 9
32000 | all | 100 | 16402 | 7551 | 5407 | 3444 | 1475 | 1657 | 0 | 258 | 45 | 0 | 9
64000 | all | 1 | 12170 | 7550 | 73 | 4547 | 1475 | 1658 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 24764 | 7550 | 11554 | 5660 | 1475 | 1658 | 1392 | 9 | 96 | 1020 | 10
64000 | all | 50 | 33976 | 7550 | 16766 | 9660 | 1475 | 1658 | 1392 | 1314 | 234 | 3577 | 10
64000 | all | 100 | 33640 | 7550 | 16352 | 9738 | 1475 | 1658 | 1392 | 1287 | 225 | 3691 | 10
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26114 | 7552 | 11554 | 7008 | 2281 | 2192 | 1392 | 9 | 96 | 1028 | 10
128000 | all | 50 | 44156 | 7552 | 21692 | 14912 | 2281 | 2192 | 1392 | 3534 | 426 | 5077 | 10
128000 | all | 100 | 73379 | 7552 | 44581 | 21246 | 2281 | 2192 | 1392 | 3374 | 690 | 11307 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26100 | 7551 | 11554 | 6995 | 2281 | 2193 | 1392 | 9 | 96 | 1014 | 10
200000 | all | 50 | 43627 | 7551 | 18359 | 17717 | 2281 | 2193 | 1392 | 7488 | 339 | 4014 | 10
200000 | all | 100 | 113859 | 7551 | 78583 | 27725 | 2281 | 2193 | 1392 | 7488 | 981 | 13380 | 10

## Counts

- Pi, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 31 of 100 at 8k.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@8k 0 against 31).
- Pi, cells in which earlier text of the person's left a request: 6 of 6; what the person was shown at that turn: mark 6.
- Pi, of those, by the product's fold: 3 (shown: mark 3).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 6 of 6; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- Pi, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 100 of 100 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 0 of 100 at 8k.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 10, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@16k 7 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 6; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- OpenCode, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 7 of 7 (0 notice); all@32k 100 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
