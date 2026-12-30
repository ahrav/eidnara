
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 2003 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2574 (16%) | 39/44 | 41/46 | 34/50 | 3438, 4557, 2970 | 6, drop (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 158 (0) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4203 (13%) | 32/59 | 51/39 | 50/41 | 5312, 7297, 7730 | 12, fold (3t, 2r) | mark | 17, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 33/63 | 47/48 | 5318, 11.6k, 15.1k | 38, harness (19t, 19r) | mark | 93, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 45/52 | 5315, 10.1k, 25.7k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 35/64 | 5320, 10.1k, 26.9k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 3153 (39%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 35/17 | - | - | 5533, -, - | 7, fold (2t, 4r) | error (prompt too long) | none | - | 7 (0) | 8 | 4096 (0) | dead: 7 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4544 (14%) | 32/26 | 32/29 | 33/25 | 5579, 6262, 6019 | 6, fold (3t, 2r) | nothing | 7, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5887 (9%) | 27/44 | 42/25 | 33/44 | 6994, 9599, 10.9k | 18, fold (3t, 7r) | nothing | 40, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 35/48 | 51/27 | 6997, 15.6k, 17.7k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 43/40 | 26/68 | 7002, 19.8k, 29.8k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 5 | 16 | 7010 (88%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8632 | 1454 | 3539 | 3640 | 41% | 42% | 3.2 | 3.7 | 10 | 49 | 0 | 220 | 11115 (69%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15991 | 1453 | 7272 | 7266 | 45% | 45% | 7.3 | 7.3 | 29 | 39 | 0 | 229 | 19758 (62%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 29387 | 1457 | 10870 | 17059 | 37% | 58% | 22.9 | 15.5 | 29 | 11 | 1 | 231 | 47307 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 44050 | 1453 | 13026 | 29572 | 30% | 67% | 38.3 | 26.8 | 29 | 4 | 0 | 229 | 79140 (62%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 48930 | 1452 | 13172 | 34305 | 27% | 70% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 82869 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 11081 (139%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 7 | 14283 | 7552 | 3927 | 2804 | 27% | 20% | 2.9 | 2.6 | 0 | 5 | 0 | 28 | 17975 (112%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 18580 | 7551 | 6419 | 4610 | 35% | 25% | 3.4 | 4 | 29 | 52 | 0 | 222 | 21397 (67%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 31319 | 7550 | 10784 | 12985 | 34% | 41% | 13.1 | 10.6 | 29 | 32 | 0 | 230 | 37632 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 51410 | 7552 | 15614 | 28244 | 30% | 55% | 36.4 | 21.3 | 29 | 11 | 0 | 230 | 79368 (62%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 62077 | 7551 | 17346 | 37180 | 28% | 60% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 115817 (58%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 3531 | 1455 | 73 | 2003 | 1785 | 197 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 4101 | 1454 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 8762 | 1454 | 3870 | 3438 | 1785 | 198 | 569 | 617 | 36 | 223 | 10
16000 | all | 50 | 11115 | 1454 | 5104 | 4557 | 1785 | 198 | 569 | 37 | 54 | 1904 | 10
16000 | all | 100 | 8843 | 1454 | 4419 | 2970 | 1785 | 198 | 569 | 369 | 39 | 0 | 10
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16547 | 1453 | 9782 | 5312 | 2591 | 198 | 1392 | 9 | 96 | 1016 | 10
32000 | all | 50 | 14391 | 1453 | 5641 | 7297 | 2591 | 198 | 1392 | 1074 | 69 | 1963 | 10
32000 | all | 100 | 15441 | 1453 | 6258 | 7730 | 2591 | 198 | 1392 | 1697 | 63 | 1779 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 34819 | 1454 | 21767 | 11598 | 2591 | 198 | 1392 | 3974 | 303 | 3130 | 10
64000 | all | 100 | 32120 | 1454 | 15553 | 15113 | 2591 | 198 | 1392 | 4670 | 306 | 5946 | 10
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16550 | 1453 | 9782 | 5315 | 2591 | 199 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 61612 | 1453 | 50038 | 10121 | 2591 | 199 | 1392 | 9 | 603 | 5317 | 10
128000 | all | 100 | 56564 | 1453 | 29375 | 25736 | 2591 | 199 | 1392 | 10889 | 549 | 10106 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16554 | 1452 | 9782 | 5320 | 2591 | 200 | 1392 | 9 | 96 | 1022 | 10
200000 | all | 50 | 61592 | 1452 | 50038 | 10102 | 2591 | 200 | 1392 | 9 | 603 | 5297 | 10
200000 | all | 100 | 77626 | 1452 | 49302 | 26872 | 2591 | 200 | 1392 | 11581 | 783 | 10315 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12168 | 7551 | 73 | 4544 | 1475 | 1655 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15713 | 7552 | 2628 | 5533 | 1475 | 1655 | 0 | 2133 | 30 | 231 | 9
32000 | all | 1 | 12168 | 7551 | 73 | 4544 | 1475 | 1655 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 17681 | 7551 | 4551 | 5579 | 1475 | 1655 | 1392 | 788 | 36 | 223 | 10
32000 | all | 50 | 19496 | 7551 | 5683 | 6262 | 1475 | 1655 | 1392 | 1458 | 45 | 227 | 10
32000 | all | 100 | 18107 | 7551 | 4537 | 6019 | 1475 | 1655 | 1392 | 1457 | 30 | 0 | 10
64000 | all | 1 | 13510 | 7550 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26058 | 7550 | 11514 | 6994 | 2281 | 2192 | 1392 | 9 | 96 | 1014 | 10
64000 | all | 50 | 22876 | 7550 | 5727 | 9599 | 2281 | 2192 | 1392 | 3427 | 78 | 219 | 10
64000 | all | 100 | 33200 | 7550 | 14722 | 10928 | 2281 | 2192 | 1392 | 3088 | 165 | 1800 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26083 | 7552 | 11534 | 6997 | 2281 | 2191 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 44812 | 7552 | 21664 | 15596 | 2281 | 2191 | 1392 | 4241 | 426 | 5055 | 10
128000 | all | 100 | 34544 | 7552 | 9277 | 17715 | 2281 | 2191 | 1392 | 10037 | 159 | 1645 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26087 | 7551 | 11534 | 7002 | 2281 | 2192 | 1392 | 9 | 96 | 1022 | 10
200000 | all | 50 | 45637 | 7551 | 18333 | 19753 | 2281 | 2192 | 1392 | 9504 | 339 | 4035 | 10
200000 | all | 100 | 115817 | 7551 | 78457 | 29809 | 2281 | 2192 | 1392 | 9504 | 981 | 13449 | 10

## Counts

- Pi, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 31 of 100 at 8k.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@8k 0 against 31).
- Pi, cells in which earlier text of the person's left a request: 6 of 6; what the person was shown at that turn: mark 6.
- Pi, of those, by the product's fold: 3 (shown: mark 3).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 6 of 6; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- Pi, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 0 of 100 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 0 of 100 at 8k.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 10, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@16k 7 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 6; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- OpenCode, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 7 of 7 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
