
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 2002 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2003 (13%) | 32/53 | 39/47 | 31/47 | 3104, 4277, 2049 | 6, drop (3t, 2r) | mark | 51, summary | mark | 100 (0) | 0 | 1 (4) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 2576 (8%) | 25/66 | 35/56 | 36/52 | 3693, 5598, 4396 | 16, fold (3t, 7r) | mark | 20, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4204 (7%) | 32/59 | 27/68 | 41/54 | 5319, 8762, 12.1k | 38, harness (19t, 19r) | mark | 76, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 39/59 | 5314, 10.1k, 19.4k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4206 (2%) | 32/59 | 16/81 | 32/66 | 5319, 10.1k, 23.5k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 3155 (39%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3153 (20%) | 35/17 | - | - | 5557, -, - | 7, fold (2t, 4r) | error (prompt too long) | none | - | 7 (0) | 8 | 4096 (0) | dead: 7 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 3154 (10%) | 23/36 | 23/33 | 21/30 | 4248, 3890, 3209 | 7, fold (3t, 2r) | nothing | 7, summary | nothing | 100 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4548 (7%) | 23/47 | 28/49 | 28/51 | 5665, 9680, 9816 | 19, fold (3t, 7r) | nothing | 33, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 34/49 | 29/61 | 6993, 14.8k, 21.2k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 41/42 | 24/69 | 6994, 17.7k, 27.7k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 5 | 16 | 7009 (88%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8390 | 1454 | 2911 | 4025 | 35% | 48% | 3.6 | 4 | 0 | 47 | 4 | 225 | 10910 (68%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15329 | 1453 | 4821 | 9055 | 31% | 59% | 9.3 | 8.9 | 10 | 39 | 0 | 229 | 21672 (68%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28370 | 1457 | 9179 | 17733 | 32% | 63% | 24.3 | 16 | 29 | 11 | 1 | 231 | 47293 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 42950 | 1453 | 11917 | 29580 | 28% | 69% | 38.3 | 26.8 | 29 | 4 | 0 | 229 | 78508 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 47850 | 1452 | 12092 | 34305 | 25% | 72% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 82898 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 11083 (139%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 7 | 14304 | 7552 | 3936 | 2816 | 28% | 20% | 2.9 | 2.6 | 0 | 5 | 0 | 28 | 18023 (113%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 17512 | 7551 | 4345 | 5615 | 25% | 32% | 4.2 | 4.8 | 0 | 52 | 0 | 225 | 20662 (65%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 30199 | 7550 | 8472 | 14177 | 28% | 47% | 16.6 | 11.1 | 29 | 30 | 0 | 230 | 37971 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49859 | 7552 | 13696 | 28611 | 27% | 57% | 36.9 | 21.6 | 29 | 7 | 0 | 230 | 78965 (62%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 60913 | 7551 | 16182 | 37180 | 27% | 61% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 113722 (57%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 4102 | 1453 | 73 | 2576 | 1785 | 200 | 569 | 9 | 3 | 0 | 10
8000 | all | 1 | 3530 | 1455 | 73 | 2002 | 1785 | 196 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 3530 | 1454 | 73 | 2003 | 1785 | 197 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 9639 | 1454 | 5081 | 3104 | 1785 | 197 | 0 | 37 | 54 | 1022 | 9
16000 | all | 50 | 10835 | 1454 | 5104 | 4277 | 1785 | 197 | 0 | 173 | 54 | 2059 | 9
16000 | all | 100 | 6629 | 1454 | 3126 | 2049 | 1785 | 197 | 0 | 37 | 21 | 0 | 9
32000 | all | 1 | 4102 | 1453 | 73 | 2576 | 1785 | 200 | 569 | 9 | 3 | 0 | 10
32000 | all | 10 | 14928 | 1453 | 9782 | 3693 | 1785 | 200 | 569 | 9 | 96 | 1024 | 10
32000 | all | 50 | 15909 | 1453 | 8858 | 5598 | 1785 | 200 | 569 | 894 | 105 | 2035 | 10
32000 | all | 100 | 12116 | 1453 | 6267 | 4396 | 1785 | 200 | 569 | 37 | 54 | 1741 | 10
64000 | all | 1 | 5731 | 1454 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16555 | 1454 | 9782 | 5319 | 2591 | 199 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 32013 | 1454 | 21797 | 8762 | 2591 | 199 | 1392 | 1173 | 273 | 3124 | 10
64000 | all | 100 | 29109 | 1454 | 15583 | 12072 | 2591 | 199 | 1392 | 1744 | 276 | 5860 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16549 | 1453 | 9782 | 5314 | 2591 | 198 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 61591 | 1453 | 50038 | 10100 | 2591 | 198 | 1392 | 9 | 603 | 5297 | 10
128000 | all | 100 | 50299 | 1453 | 29435 | 19411 | 2591 | 198 | 1392 | 4646 | 489 | 10085 | 10
200000 | all | 1 | 5731 | 1452 | 73 | 4206 | 2591 | 201 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16553 | 1452 | 9782 | 5319 | 2591 | 201 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61611 | 1452 | 50038 | 10121 | 2591 | 201 | 1392 | 9 | 603 | 5315 | 10
200000 | all | 100 | 74238 | 1452 | 49302 | 23484 | 2591 | 201 | 1392 | 8153 | 783 | 10354 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 10778 | 7551 | 73 | 3154 | 1475 | 1658 | 0 | 9 | 3 | 0 | 9
8000 | all | 1 | 10779 | 7551 | 73 | 3155 | 1475 | 1659 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10778 | 7552 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15751 | 7552 | 2642 | 5557 | 1475 | 1657 | 0 | 2157 | 30 | 229 | 9
32000 | all | 1 | 10778 | 7551 | 73 | 3154 | 1475 | 1658 | 0 | 9 | 3 | 0 | 9
32000 | all | 10 | 18499 | 7551 | 6700 | 4248 | 1475 | 1658 | 0 | 37 | 57 | 1012 | 9
32000 | all | 50 | 17154 | 7551 | 5713 | 3890 | 1475 | 1658 | 0 | 476 | 45 | 227 | 9
32000 | all | 100 | 15321 | 7551 | 4561 | 3209 | 1475 | 1658 | 0 | 37 | 30 | 0 | 9
64000 | all | 1 | 12171 | 7550 | 73 | 4548 | 1475 | 1659 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 24789 | 7550 | 11574 | 5665 | 1475 | 1659 | 1392 | 9 | 96 | 1024 | 10
64000 | all | 50 | 34022 | 7550 | 16792 | 9680 | 1475 | 1659 | 1392 | 1320 | 234 | 3590 | 10
64000 | all | 100 | 35606 | 7550 | 18240 | 9816 | 1475 | 1659 | 1392 | 1293 | 237 | 3750 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26079 | 7552 | 11534 | 6993 | 2281 | 2191 | 1392 | 9 | 96 | 1014 | 10
128000 | all | 50 | 44055 | 7552 | 21664 | 14839 | 2281 | 2191 | 1392 | 3504 | 426 | 5035 | 10
128000 | all | 100 | 73243 | 7552 | 44515 | 21176 | 2281 | 2191 | 1392 | 3358 | 690 | 11254 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26079 | 7551 | 11534 | 6994 | 2281 | 2192 | 1392 | 9 | 96 | 1014 | 10
200000 | all | 50 | 43583 | 7551 | 18333 | 17699 | 2281 | 2192 | 1392 | 7454 | 339 | 4031 | 10
200000 | all | 100 | 113722 | 7551 | 78457 | 27714 | 2281 | 2192 | 1392 | 7454 | 981 | 13404 | 10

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
