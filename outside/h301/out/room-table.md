
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 4202 (53%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 2 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 4203 (26%) | 61/24 | 49/37 | 61/23 | 5892, 5169, 5644 | 6, fold (3t, 2r) | mark | 8, summary | mark | 0 (1) | 0 | 1 (9) | 92 (8 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4205 (13%) | 32/59 | 44/49 | 57/32 | 5316, 9057, 6879 | 16, fold (5t, 7r) | mark | 28, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4202 (7%) | 32/59 | 33/63 | 47/49 | 5309, 11.6k, 16.0k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4205 (3%) | 32/59 | 16/81 | 46/51 | 5316, 10.1k, 26.7k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4206 (2%) | 32/59 | 16/81 | 35/64 | 5321, 10.1k, 26.9k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 5887 (74%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 5887 (37%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 5887 (18%) | 38/27 | 44/21 | 45/18 | 8235, 9365, 9343 | 8, fold (3t, 2r) | nothing | 13, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5888 (9%) | 27/44 | 38/44 | 37/44 | 6999, 15.3k, 15.1k | 22, fold (5t, 7r) | nothing | 82, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 35/48 | 37/54 | 7004, 15.6k, 30.2k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 43/40 | 26/68 | 6999, 19.8k, 29.8k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 4 | 16 | 8828 (110%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 92 | 9932 | 1470 | 5892 | 2570 | 59% | 26% | 2.1 | 2.7 | 29 | 74 | 11 | 229 | 11697 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17512 | 1453 | 7841 | 8218 | 45% | 47% | 8 | 8.2 | 29 | 37 | 0 | 227 | 23292 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 30238 | 1457 | 11134 | 17647 | 37% | 58% | 23.9 | 16 | 29 | 10 | 1 | 231 | 47277 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 45033 | 1453 | 13401 | 30179 | 30% | 67% | 37.8 | 27.6 | 29 | 4 | 0 | 229 | 80365 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 48936 | 1452 | 13179 | 34305 | 27% | 70% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 83636 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 13815 (173%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 2 | 14819 | 7552 | 5895 | 1372 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 11 | 17481 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 21466 | 7551 | 9403 | 4513 | 44% | 21% | 3.7 | 3.8 | 29 | 43 | 0 | 222 | 25417 (79%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33984 | 7550 | 12471 | 13963 | 37% | 41% | 13.8 | 11.6 | 29 | 28 | 0 | 230 | 42421 (66%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 53466 | 7552 | 16154 | 29761 | 30% | 56% | 37.8 | 22.5 | 29 | 9 | 0 | 230 | 83056 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 62128 | 7551 | 17338 | 37240 | 28% | 60% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 115898 (58%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 5730 | 1455 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 10 | 9724 | 1546 | 2286 | 5892 | 2591 | 198 | 1392 | 1451 | 33 | 227 | 0
16000 | all | 50 | 10452 | 1454 | 3829 | 5169 | 2591 | 198 | 1392 | 717 | 36 | 225 | 10
16000 | all | 100 | 9265 | 1454 | 2167 | 5644 | 2591 | 198 | 1392 | 1438 | 15 | 0 | 10
32000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16551 | 1453 | 9782 | 5316 | 2591 | 200 | 1392 | 9 | 96 | 1018 | 10
32000 | all | 50 | 20694 | 1453 | 10184 | 9057 | 2591 | 200 | 1392 | 2722 | 126 | 2016 | 10
32000 | all | 100 | 12170 | 1453 | 3838 | 6879 | 2591 | 200 | 1392 | 2653 | 33 | 0 | 10
64000 | all | 1 | 5729 | 1454 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16545 | 1454 | 9782 | 5309 | 2591 | 197 | 1392 | 9 | 96 | 1014 | 10
64000 | all | 50 | 34806 | 1454 | 21767 | 11585 | 2591 | 197 | 1392 | 3968 | 303 | 3124 | 10
64000 | all | 100 | 34080 | 1454 | 16659 | 15967 | 2591 | 197 | 1392 | 5533 | 309 | 5935 | 10
128000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16551 | 1453 | 9782 | 5316 | 2591 | 200 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 61607 | 1453 | 50038 | 10116 | 2591 | 200 | 1392 | 9 | 603 | 5311 | 10
128000 | all | 100 | 57518 | 1453 | 29375 | 26690 | 2591 | 200 | 1392 | 11857 | 549 | 10091 | 10
200000 | all | 1 | 5731 | 1452 | 73 | 4206 | 2591 | 201 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16555 | 1452 | 9782 | 5321 | 2591 | 201 | 1392 | 9 | 96 | 1022 | 10
200000 | all | 50 | 61599 | 1452 | 50038 | 10109 | 2591 | 201 | 1392 | 9 | 603 | 5303 | 10
200000 | all | 100 | 77640 | 1452 | 49302 | 26886 | 2591 | 201 | 1392 | 11581 | 783 | 10328 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
32000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 21613 | 7551 | 5827 | 8235 | 2281 | 2192 | 1392 | 2079 | 48 | 233 | 10
32000 | all | 50 | 21427 | 7551 | 4511 | 9365 | 2281 | 2192 | 1392 | 3220 | 39 | 231 | 10
32000 | all | 100 | 20605 | 7551 | 3711 | 9343 | 2281 | 2192 | 1392 | 3444 | 24 | 0 | 10
64000 | all | 1 | 13511 | 7550 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26083 | 7550 | 11534 | 6999 | 2281 | 2193 | 1392 | 9 | 96 | 1018 | 10
64000 | all | 50 | 40686 | 7550 | 17810 | 15326 | 2281 | 2193 | 1392 | 5598 | 270 | 3582 | 10
64000 | all | 100 | 40350 | 7550 | 17673 | 15127 | 2281 | 2193 | 1392 | 5298 | 225 | 3728 | 10
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26110 | 7552 | 11554 | 7004 | 2281 | 2192 | 1392 | 9 | 96 | 1024 | 10
128000 | all | 50 | 44877 | 7552 | 21692 | 15633 | 2281 | 2192 | 1392 | 4267 | 426 | 5065 | 10
128000 | all | 100 | 82235 | 7552 | 44521 | 30162 | 2281 | 2192 | 1392 | 12216 | 750 | 11321 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26104 | 7551 | 11554 | 6999 | 2281 | 2193 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 45681 | 7551 | 18359 | 19771 | 2281 | 2193 | 1392 | 9544 | 339 | 4012 | 10
200000 | all | 100 | 115898 | 7551 | 78583 | 29764 | 2281 | 2193 | 1392 | 9544 | 981 | 13363 | 10

## Counts

- Pi, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 31 of 100 at 8k.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 2 of 6 (all@8k 0 against 31; all@16k 92 against 100).
- Pi, cells in which earlier text of the person's left a request: 6 of 6; what the person was shown at that turn: mark 6.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 6 of 6; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- Pi, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 0 of 92 (1 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 1 of 6 (all@8k); the harness alone at those windows answered 0 of 100 at 8k.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 2, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@16k 2 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 4 of 6; what the person was shown at that turn: nothing 4.
- OpenCode, of those, by the product's fold: 4 (shown: nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 4 of 4; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- OpenCode, answered turns whose request went out without the memory block, in the 6 cells with the block on: all@8k 0 of 0 (0 notice); all@16k 0 of 2 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
