
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2004 (13%) | 32/49 | 30/54 | 25/55 | 2557, 2624, 2040 | 6, fold (3t, 2r) | mark | 9, summary | mark | 100 (0) | 0 | 1 (2) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 2576 (8%) | 25/66 | 32/58 | 27/65 | 3689, 4929, 4781 | 16, fold (3t, 7r) | mark | 25, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 24/71 | 34/61 | 5318, 7523, 9177 | 38, harness (19t, 19r) | mark | 89, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 37/59 | 5312, 10.1k, 12.7k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4204 (2%) | 32/59 | 16/81 | 23/75 | 5317, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 23/28 | 38/13 | - | 3482, 5837, - | 6, fold (2t, 1r) | error (prompt too long) | 60, summary | error (prompt too long) | 28 (0) | 37 | 4096 (0) | dead: 28 answered, last 60
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 3151 (10%) | 25/35 | 26/28 | 24/31 | 4682, 4315, 3970 | 7, fold (3t, 2r) | nothing | 16, summary | nothing | 100 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4546 (7%) | 23/47 | 26/54 | 25/54 | 5659, 9759, 8807 | 20, fold (3t, 7r) | nothing | 72, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 28/53 | 24/65 | 6999, 11.6k, 16.4k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 31/49 | 17/75 | 7000, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8396 | 1462 | 2820 | 4114 | 34% | 49% | 3.7 | 4.1 | 0 | 43 | 2 | 227 | 11781 (74%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15859 | 1453 | 4762 | 9644 | 30% | 61% | 9.9 | 9.5 | 10 | 37 | 0 | 229 | 21666 (68%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28512 | 1457 | 7861 | 19194 | 28% | 67% | 25.2 | 17.5 | 29 | 10 | 1 | 231 | 47301 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43085 | 1453 | 9407 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78156 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45680 | 1452 | 9897 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82884 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 28 | 15136 | 7556 | 4757 | 2823 | 31% | 19% | 3.8 | 2.5 | 0 | 26 | 0 | 117 | 17671 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 17794 | 7551 | 4538 | 5706 | 26% | 32% | 4.1 | 4.9 | 0 | 48 | 0 | 230 | 20436 (64%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 30708 | 7550 | 7891 | 15267 | 26% | 50% | 20.4 | 11.4 | 29 | 29 | 0 | 230 | 38191 (60%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49145 | 7552 | 11491 | 30102 | 23% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 77898 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56656 | 7551 | 11896 | 37209 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104119 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 4102 | 1453 | 73 | 2576 | 1785 | 200 | 569 | 9 | 3 | 0 | 10
16000 | all | 1 | 3531 | 1454 | 73 | 2004 | 1785 | 198 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 7900 | 1454 | 3889 | 2557 | 1785 | 198 | 0 | 308 | 36 | 221 | 9
16000 | all | 50 | 8892 | 1454 | 4814 | 2624 | 1785 | 198 | 0 | 368 | 45 | 219 | 9
16000 | all | 100 | 8254 | 1659 | 4555 | 2040 | 1785 | 198 | 0 | 9 | 48 | 0 | 0
32000 | all | 1 | 4102 | 1453 | 73 | 2576 | 1785 | 200 | 569 | 9 | 3 | 0 | 10
32000 | all | 10 | 14924 | 1453 | 9782 | 3689 | 1785 | 200 | 569 | 9 | 96 | 1020 | 10
32000 | all | 50 | 15249 | 1453 | 8867 | 4929 | 1785 | 200 | 569 | 916 | 96 | 1353 | 10
32000 | all | 100 | 17594 | 1453 | 11360 | 4781 | 1785 | 200 | 569 | 917 | 111 | 1189 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 30774 | 1454 | 21797 | 7523 | 2591 | 198 | 1392 | 879 | 273 | 2180 | 10
64000 | all | 100 | 27320 | 1454 | 16689 | 9177 | 2591 | 198 | 1392 | 1685 | 279 | 3022 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16547 | 1453 | 9782 | 5312 | 2591 | 198 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 61585 | 1453 | 50038 | 10094 | 2591 | 198 | 1392 | 9 | 603 | 5291 | 10
128000 | all | 100 | 34742 | 1453 | 20574 | 12715 | 2591 | 198 | 1392 | 3055 | 396 | 5073 | 10
200000 | all | 1 | 5729 | 1452 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16551 | 1452 | 9782 | 5317 | 2591 | 199 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61603 | 1452 | 50038 | 10113 | 2591 | 199 | 1392 | 9 | 603 | 5309 | 10
200000 | all | 100 | 65997 | 1452 | 49383 | 15162 | 2591 | 199 | 1392 | 2869 | 702 | 7399 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 10775 | 7551 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15405 | 7552 | 4371 | 3482 | 1475 | 1655 | 0 | 156 | 27 | 169 | 0
16000 | all | 50 | 15343 | 7552 | 1954 | 5837 | 1475 | 1655 | 0 | 2612 | 36 | 50 | 9
32000 | all | 1 | 10775 | 7551 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
32000 | all | 10 | 18897 | 7551 | 6664 | 4682 | 1475 | 1655 | 0 | 462 | 57 | 1024 | 9
32000 | all | 50 | 16372 | 7551 | 4506 | 4315 | 1475 | 1655 | 0 | 913 | 36 | 227 | 9
32000 | all | 100 | 16693 | 7551 | 5172 | 3970 | 1475 | 1655 | 0 | 792 | 39 | 0 | 9
64000 | all | 1 | 12169 | 7550 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 24743 | 7550 | 11534 | 5659 | 1475 | 1657 | 1392 | 9 | 96 | 1020 | 10
64000 | all | 50 | 37265 | 7550 | 19956 | 9759 | 1475 | 1657 | 1392 | 1687 | 342 | 3196 | 10
64000 | all | 100 | 35624 | 7550 | 19267 | 8807 | 1475 | 1657 | 1392 | 1823 | 267 | 2183 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26085 | 7552 | 11534 | 6999 | 2281 | 2191 | 1392 | 9 | 96 | 1020 | 10
128000 | all | 50 | 40840 | 7552 | 21664 | 11624 | 2281 | 2191 | 1392 | 1043 | 426 | 4281 | 10
128000 | all | 100 | 68421 | 7552 | 44515 | 16354 | 2281 | 2191 | 1392 | 3073 | 690 | 6717 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26085 | 7551 | 11534 | 7000 | 2281 | 2192 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 37699 | 7551 | 18384 | 11764 | 2281 | 2192 | 1392 | 2315 | 288 | 3286 | 10
200000 | all | 100 | 104119 | 7551 | 78508 | 18060 | 2281 | 2192 | 1392 | 2315 | 930 | 8940 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 5 (none).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 100 of 100 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 60, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 28 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 28 of 28 (0 notice); all@32k 100 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
