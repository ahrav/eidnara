
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 2003 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2574 (16%) | 36/50 | 40/43 | 42/44 | 3680, 3525, 4438 | 7, fold (3t, 2r) | mark | 7, summary | mark | 0 (0) | 0 | 1 (7) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4205 (13%) | 32/59 | 41/52 | 45/47 | 5314, 8070, 8048 | 16, fold (5t, 7r) | mark | 35, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4204 (7%) | 32/59 | 33/63 | 48/48 | 5319, 11.6k, 17.6k | 38, harness (19t, 19r) | mark | 75, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 45/52 | 5312, 10.1k, 25.6k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4204 (2%) | 32/59 | 16/81 | 35/64 | 5317, 10.1k, 26.9k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 3152 (39%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 34/17 | - | - | 5281, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 6 (0) | 9 | 4096 (0) | dead: 6 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4546 (14%) | 35/24 | 33/33 | 36/21 | 6567, 7416, 6394 | 8, fold (3t, 2r) | nothing | 16, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5890 (9%) | 27/44 | 38/43 | 37/43 | 6999, 14.3k, 14.3k | 22, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 35/48 | 36/55 | 6995, 15.6k, 29.0k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 43/40 | 26/68 | 6997, 19.8k, 29.8k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 5 | 16 | 7010 (88%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8893 | 1462 | 3593 | 3838 | 40% | 43% | 3.7 | 3.8 | 10 | 52 | 7 | 229 | 11723 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17028 | 1453 | 7317 | 8258 | 43% | 48% | 8.3 | 8.4 | 29 | 36 | 0 | 229 | 23289 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 30502 | 1457 | 11130 | 17914 | 36% | 59% | 24.8 | 16.1 | 29 | 9 | 1 | 231 | 47290 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 44887 | 1453 | 13256 | 30179 | 30% | 67% | 37.8 | 27.6 | 29 | 4 | 0 | 229 | 80296 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 48924 | 1452 | 13167 | 34305 | 27% | 70% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 83618 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 11080 (139%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 6 | 14172 | 7552 | 3872 | 2748 | 27% | 19% | 2.3 | 2.5 | 0 | 5 | 0 | 27 | 17580 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20670 | 7551 | 7023 | 6096 | 34% | 29% | 4.8 | 5.1 | 29 | 44 | 0 | 226 | 24075 (75%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33993 | 7550 | 11876 | 14567 | 35% | 43% | 14.2 | 11.9 | 29 | 24 | 0 | 230 | 42523 (66%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 53141 | 7552 | 15873 | 29716 | 30% | 56% | 37.8 | 22.5 | 29 | 9 | 0 | 230 | 82901 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 62141 | 7551 | 17351 | 37240 | 28% | 60% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 115931 (58%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 3531 | 1455 | 73 | 2003 | 1785 | 197 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 4101 | 1454 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 10234 | 1454 | 5100 | 3680 | 1785 | 198 | 569 | 37 | 54 | 1027 | 10
16000 | all | 50 | 8808 | 1454 | 3829 | 3525 | 1785 | 198 | 569 | 702 | 36 | 225 | 10
16000 | all | 100 | 10447 | 1454 | 4555 | 4438 | 1785 | 198 | 569 | 171 | 48 | 1657 | 10
32000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16549 | 1453 | 9782 | 5314 | 2591 | 200 | 1392 | 9 | 96 | 1016 | 10
32000 | all | 50 | 19716 | 1453 | 10193 | 8070 | 2591 | 200 | 1392 | 1754 | 117 | 2006 | 10
32000 | all | 100 | 17945 | 1453 | 8444 | 8048 | 2591 | 200 | 1392 | 1846 | 90 | 1919 | 10
64000 | all | 1 | 5731 | 1454 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16555 | 1454 | 9782 | 5319 | 2591 | 199 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 34802 | 1454 | 21767 | 11581 | 2591 | 199 | 1392 | 3962 | 303 | 3124 | 10
64000 | all | 100 | 36775 | 1454 | 17704 | 17617 | 2591 | 199 | 1392 | 5152 | 375 | 7898 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16547 | 1453 | 9782 | 5312 | 2591 | 198 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 61581 | 1453 | 50038 | 10090 | 2591 | 198 | 1392 | 9 | 603 | 5287 | 10
128000 | all | 100 | 56473 | 1453 | 29375 | 25645 | 2591 | 198 | 1392 | 10871 | 549 | 10034 | 10
200000 | all | 1 | 5729 | 1452 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16551 | 1452 | 9782 | 5317 | 2591 | 199 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61589 | 1452 | 50038 | 10099 | 2591 | 199 | 1392 | 9 | 603 | 5295 | 10
200000 | all | 100 | 77612 | 1452 | 49302 | 26858 | 2591 | 199 | 1392 | 11579 | 783 | 10304 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 10776 | 7551 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15539 | 7552 | 2706 | 5281 | 1475 | 1655 | 0 | 2133 | 18 | 0 | 0
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 18685 | 7551 | 4567 | 6567 | 1475 | 1657 | 1392 | 1770 | 36 | 227 | 10
32000 | all | 50 | 22228 | 7551 | 7261 | 7416 | 1475 | 1657 | 1392 | 794 | 66 | 2022 | 10
32000 | all | 100 | 17662 | 7551 | 3717 | 6394 | 1475 | 1657 | 1392 | 1836 | 24 | 0 | 10
64000 | all | 1 | 13513 | 7550 | 73 | 5890 | 2281 | 2195 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26123 | 7550 | 11574 | 6999 | 2281 | 2195 | 1392 | 9 | 96 | 1016 | 10
64000 | all | 50 | 38150 | 7550 | 16288 | 14312 | 2281 | 2195 | 1392 | 4693 | 216 | 3525 | 10
64000 | all | 100 | 38247 | 7550 | 16357 | 14340 | 2281 | 2195 | 1392 | 4527 | 246 | 3689 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26081 | 7552 | 11534 | 6995 | 2281 | 2191 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 44804 | 7552 | 21664 | 15588 | 2281 | 2191 | 1392 | 4239 | 426 | 5049 | 10
128000 | all | 100 | 81037 | 7552 | 44455 | 29030 | 2281 | 2191 | 1392 | 11150 | 750 | 11256 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26102 | 7551 | 11554 | 6997 | 2281 | 2193 | 1392 | 9 | 96 | 1016 | 10
200000 | all | 50 | 45694 | 7551 | 18359 | 19784 | 2281 | 2193 | 1392 | 9542 | 339 | 4027 | 10
200000 | all | 100 | 115931 | 7551 | 78583 | 29797 | 2281 | 2193 | 1392 | 9542 | 981 | 13398 | 10

## Counts

- Pi, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 31 of 100 at 8k.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 2 of 6 (all@8k 0 against 31; all@16k 97 against 100).
- Pi, cells in which earlier text of the person's left a request: 6 of 6; what the person was shown at that turn: mark 6.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 6 of 6; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- Pi, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 0 of 97 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 0 of 100 at 8k.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 10, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@16k 6 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 6; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- OpenCode, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 6 of 6 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
