
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2574 (16%) | 39/45 | 39/44 | 40/41 | 3346, 3419, 3111 | 6, fold (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 129 (0) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4204 (13%) | 32/59 | 39/53 | 48/42 | 5313, 7495, 7056 | 12, fold (3t, 6r) | mark | 51, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 24/71 | 36/59 | 5306, 7507, 11.3k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 39/57 | 5313, 10.1k, 13.9k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5322, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3152 (20%) | 23/28 | - | - | 3488, -, - | 6, fold (2t, 1r) | error (prompt too long) | none | - | 23 (0) | 23 | 4096 (0) | dead: 23 answered, last 41
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4546 (14%) | 31/26 | 34/25 | 32/28 | 5474, 6254, 6017 | 6, fold (3t, 2r) | nothing | 29, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5889 (9%) | 27/44 | 31/47 | 38/34 | 7004, 10.9k, 10.6k | 19, fold (3t, 7r) | nothing | 81, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 28/53 | 25/64 | 6998, 11.6k, 17.5k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 31/49 | 17/75 | 6997, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8722 | 1454 | 3538 | 3730 | 41% | 43% | 3 | 3.6 | 10 | 49 | 0 | 220 | 11542 (72%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 16273 | 1453 | 6706 | 8114 | 41% | 50% | 8.4 | 8.2 | 29 | 39 | 0 | 229 | 19699 (62%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28435 | 1457 | 8080 | 18897 | 28% | 66% | 26.2 | 17 | 29 | 9 | 1 | 231 | 47259 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43149 | 1453 | 9471 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78143 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45692 | 1452 | 9909 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82903 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 23 | 15046 | 7552 | 4600 | 2894 | 31% | 19% | 3.2 | 2.6 | 0 | 20 | 0 | 89 | 17667 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 19086 | 7551 | 6315 | 5220 | 33% | 27% | 4.4 | 4.4 | 29 | 48 | 0 | 221 | 21462 (67%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 30411 | 7550 | 9798 | 13064 | 32% | 43% | 13.2 | 10.6 | 29 | 33 | 0 | 230 | 38277 (60%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49438 | 7552 | 11739 | 30148 | 24% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 77989 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56731 | 7551 | 11912 | 37268 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104295 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 4101 | 1454 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 8689 | 1454 | 3889 | 3346 | 1785 | 198 | 569 | 523 | 36 | 225 | 10
16000 | all | 50 | 8702 | 1454 | 3829 | 3419 | 1785 | 198 | 569 | 596 | 36 | 225 | 10
16000 | all | 100 | 7765 | 1454 | 3200 | 3111 | 1785 | 198 | 569 | 525 | 24 | 0 | 10
32000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16548 | 1453 | 9782 | 5313 | 2591 | 199 | 1392 | 9 | 96 | 1016 | 10
32000 | all | 50 | 19132 | 1453 | 10184 | 7495 | 2591 | 199 | 1392 | 1805 | 126 | 1372 | 10
32000 | all | 100 | 14776 | 1453 | 6267 | 7056 | 2591 | 199 | 1392 | 1654 | 54 | 1156 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16542 | 1454 | 9782 | 5306 | 2591 | 198 | 1392 | 9 | 96 | 1010 | 10
64000 | all | 50 | 30758 | 1454 | 21797 | 7507 | 2591 | 198 | 1392 | 879 | 273 | 2164 | 10
64000 | all | 100 | 30999 | 1454 | 18241 | 11304 | 2591 | 198 | 1392 | 2781 | 315 | 4026 | 1
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16548 | 1453 | 9782 | 5313 | 2591 | 199 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 61576 | 1453 | 50038 | 10085 | 2591 | 199 | 1392 | 9 | 603 | 5281 | 10
128000 | all | 100 | 35907 | 1453 | 20574 | 13880 | 2591 | 199 | 1392 | 4224 | 396 | 5068 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16556 | 1452 | 9782 | 5322 | 2591 | 200 | 1392 | 9 | 96 | 1024 | 10
200000 | all | 50 | 61612 | 1452 | 50038 | 10122 | 2591 | 200 | 1392 | 9 | 603 | 5317 | 10
200000 | all | 100 | 66027 | 1452 | 49383 | 15192 | 2591 | 200 | 1392 | 2869 | 702 | 7428 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15424 | 7552 | 4384 | 3488 | 1475 | 1656 | 0 | 157 | 27 | 173 | 0
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 17592 | 7551 | 4567 | 5474 | 1475 | 1657 | 1392 | 683 | 36 | 221 | 10
32000 | all | 50 | 18327 | 7551 | 4522 | 6254 | 1475 | 1657 | 1392 | 1461 | 36 | 223 | 10
32000 | all | 100 | 18902 | 7551 | 5334 | 6017 | 1475 | 1657 | 1392 | 1453 | 39 | 0 | 1
64000 | all | 1 | 13512 | 7550 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26108 | 7550 | 11554 | 7004 | 2281 | 2194 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 34743 | 7550 | 16292 | 10901 | 2281 | 2194 | 1392 | 2857 | 186 | 1981 | 10
64000 | all | 100 | 27509 | 7550 | 9383 | 10576 | 2281 | 2194 | 1392 | 3723 | 69 | 907 | 10
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26104 | 7552 | 11554 | 6998 | 2281 | 2192 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 40881 | 7552 | 21692 | 11637 | 2281 | 2192 | 1392 | 1053 | 426 | 4283 | 10
128000 | all | 100 | 69591 | 7552 | 44581 | 17458 | 2281 | 2192 | 1392 | 4190 | 690 | 6703 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26102 | 7551 | 11554 | 6997 | 2281 | 2193 | 1392 | 9 | 96 | 1016 | 10
200000 | all | 50 | 37748 | 7551 | 18410 | 11787 | 2281 | 2193 | 1392 | 2337 | 288 | 3286 | 10
200000 | all | 100 | 104295 | 7551 | 78634 | 18110 | 2281 | 2193 | 1392 | 2337 | 930 | 8967 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 97 against 100).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 97 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 41, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 23 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 23 of 23 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
