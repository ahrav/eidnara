
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2574 (16%) | 39/44 | 40/44 | 46/33 | 3459, 3522, 3168 | 7, fold (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 1 (0) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4202 (13%) | 32/59 | 44/48 | 37/55 | 5313, 7205, 7053 | 16, fold (5t, 7r) | mark | 49, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4204 (7%) | 32/59 | 24/71 | 36/59 | 5319, 7524, 12.2k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 40/56 | 5318, 10.1k, 14.1k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4206 (2%) | 32/59 | 16/81 | 23/75 | 5321, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3152 (20%) | - | - | - | -, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 19 (0) | 19 | 4096 (0) | dead: 19 answered, last 33
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4546 (14%) | 26/41 | 35/30 | 32/36 | 5883, 7826, 7586 | 8, fold (3t, 2r) | nothing | 56, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5888 (9%) | 27/44 | 38/34 | 34/47 | 7001, 10.2k, 13.3k | 22, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 28/53 | 28/59 | 6996, 11.6k, 16.9k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 31/49 | 17/75 | 6998, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 98 | 8964 | 1454 | 3641 | 3868 | 41% | 43% | 3.3 | 3.7 | 10 | 49 | 0 | 223 | 11573 (72%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17850 | 1453 | 6651 | 9747 | 37% | 55% | 10.6 | 9.6 | 29 | 35 | 0 | 229 | 23289 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 29811 | 1457 | 8226 | 20127 | 28% | 68% | 28.5 | 17.9 | 29 | 7 | 1 | 231 | 47299 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43516 | 1453 | 9600 | 32463 | 22% | 75% | 39.9 | 29.9 | 29 | 4 | 0 | 229 | 80638 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45680 | 1452 | 9896 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 83640 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 19 | 15023 | 7552 | 4165 | 3307 | 28% | 22% | 4.5 | 2.9 | 0 | 16 | 0 | 72 | 17673 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20852 | 7551 | 6877 | 6424 | 33% | 31% | 5.8 | 5.4 | 29 | 41 | 0 | 226 | 24600 (77%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33684 | 7550 | 10177 | 15957 | 30% | 47% | 17.1 | 12.9 | 29 | 22 | 0 | 230 | 42559 (66%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 48769 | 7552 | 11641 | 29575 | 24% | 61% | 38 | 22.2 | 29 | 6 | 0 | 230 | 82806 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56665 | 7551 | 11905 | 37209 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104158 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5728 | 1453 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 4101 | 1454 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 8764 | 1454 | 3851 | 3459 | 1785 | 198 | 569 | 636 | 36 | 225 | 10
16000 | all | 50 | 8878 | 1454 | 3902 | 3522 | 1785 | 198 | 569 | 702 | 39 | 219 | 10
16000 | all | 100 | 6919 | 1454 | 2297 | 3168 | 1785 | 198 | 569 | 600 | 15 | 0 | 1
32000 | all | 1 | 5728 | 1453 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16548 | 1453 | 9782 | 5313 | 2591 | 197 | 1392 | 9 | 96 | 1018 | 10
32000 | all | 50 | 16540 | 1453 | 7882 | 7205 | 2591 | 197 | 1392 | 1874 | 75 | 1066 | 10
32000 | all | 100 | 18863 | 1453 | 10357 | 7053 | 2591 | 197 | 1392 | 1795 | 108 | 960 | 10
64000 | all | 1 | 5731 | 1454 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16555 | 1454 | 9782 | 5319 | 2591 | 199 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 30775 | 1454 | 21797 | 7524 | 2591 | 199 | 1392 | 879 | 273 | 2180 | 10
64000 | all | 100 | 33555 | 1454 | 19923 | 12178 | 2591 | 199 | 1392 | 2676 | 378 | 4932 | 10
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16553 | 1453 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
128000 | all | 50 | 61605 | 1453 | 50038 | 10114 | 2591 | 198 | 1392 | 9 | 603 | 5311 | 10
128000 | all | 100 | 35619 | 1453 | 20066 | 14100 | 2591 | 198 | 1392 | 4441 | 381 | 5087 | 10
200000 | all | 1 | 5731 | 1452 | 73 | 4206 | 2591 | 201 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16555 | 1452 | 9782 | 5321 | 2591 | 201 | 1392 | 9 | 96 | 1022 | 10
200000 | all | 50 | 61603 | 1452 | 50038 | 10113 | 2591 | 201 | 1392 | 9 | 603 | 5307 | 10
200000 | all | 100 | 65985 | 1452 | 49383 | 15150 | 2591 | 201 | 1392 | 2869 | 702 | 7385 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 22813 | 7551 | 9379 | 5883 | 1475 | 1657 | 1392 | 258 | 75 | 1016 | 10
32000 | all | 50 | 22073 | 7551 | 6696 | 7826 | 1475 | 1657 | 1392 | 1974 | 60 | 1258 | 10
32000 | all | 100 | 23682 | 7551 | 8545 | 7586 | 1475 | 1657 | 1392 | 1877 | 63 | 1112 | 10
64000 | all | 1 | 13511 | 7550 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26085 | 7550 | 11534 | 7001 | 2281 | 2193 | 1392 | 9 | 96 | 1020 | 10
64000 | all | 50 | 27053 | 7550 | 9290 | 10213 | 2281 | 2193 | 1392 | 3208 | 75 | 1054 | 10
64000 | all | 100 | 39142 | 7550 | 18245 | 13347 | 2281 | 2193 | 1392 | 4145 | 282 | 3053 | 1
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26102 | 7552 | 11554 | 6996 | 2281 | 2192 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 40863 | 7552 | 21692 | 11619 | 2281 | 2192 | 1392 | 1053 | 426 | 4265 | 10
128000 | all | 100 | 60174 | 7552 | 35672 | 16950 | 2281 | 2192 | 1392 | 4717 | 600 | 5758 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26083 | 7551 | 11534 | 6998 | 2281 | 2192 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 37704 | 7551 | 18384 | 11769 | 2281 | 2192 | 1392 | 2315 | 288 | 3291 | 10
200000 | all | 100 | 104158 | 7551 | 78508 | 18099 | 2281 | 2192 | 1392 | 2315 | 930 | 8979 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 98 against 100).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 98 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 33, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 19 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 19 of 19 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
