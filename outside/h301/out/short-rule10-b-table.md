
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2004 (13%) | 32/49 | 30/54 | 25/55 | 2559, 2628, 2040 | 6, fold (3t, 2r) | mark | 9, summary | mark | 100 (0) | 0 | 1 (2) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 2574 (8%) | 25/66 | 32/58 | 27/65 | 3685, 4924, 4783 | 16, fold (3t, 7r) | mark | 25, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 24/71 | 35/60 | 5318, 7525, 10.2k | 38, harness (19t, 19r) | mark | 98, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 37/59 | 5321, 10.1k, 12.8k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5318, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 23/28 | - | - | 3482, -, - | 6, fold (2t, 1r) | error (prompt too long) | none | - | 24 (0) | 25 | 4096 (0) | dead: 24 answered, last 44
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 3153 (10%) | 25/35 | 26/28 | 25/37 | 4692, 4318, 4985 | 7, fold (3t, 2r) | nothing | 16, summary | nothing | 100 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4547 (7%) | 23/47 | 27/53 | 25/54 | 5656, 9717, 8791 | 19, fold (3t, 7r) | nothing | 72, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 28/53 | 24/65 | 7006, 11.7k, 16.4k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 31/49 | 17/75 | 6996, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8397 | 1462 | 2820 | 4114 | 34% | 49% | 3.7 | 4.1 | 0 | 43 | 2 | 227 | 11783 (74%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15857 | 1453 | 4761 | 9644 | 30% | 61% | 9.9 | 9.5 | 10 | 37 | 0 | 229 | 21661 (68%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28479 | 1457 | 7892 | 19129 | 28% | 67% | 25.6 | 17.3 | 29 | 9 | 1 | 231 | 47295 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43115 | 1453 | 9438 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78215 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45682 | 1452 | 9899 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82887 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 24 | 15069 | 7552 | 4567 | 2950 | 30% | 20% | 3.8 | 2.6 | 0 | 20 | 0 | 92 | 17640 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 17895 | 7551 | 4546 | 5798 | 25% | 32% | 4.2 | 5 | 0 | 48 | 0 | 229 | 21461 (67%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 30535 | 7550 | 7868 | 15116 | 26% | 50% | 20.1 | 11.2 | 29 | 29 | 0 | 230 | 37902 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49219 | 7552 | 11519 | 30148 | 23% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 78028 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56658 | 7551 | 11899 | 37209 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104148 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 4100 | 1453 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 1 | 3531 | 1454 | 73 | 2004 | 1785 | 198 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 7902 | 1454 | 3889 | 2559 | 1785 | 198 | 0 | 308 | 36 | 223 | 9
16000 | all | 50 | 8896 | 1454 | 4814 | 2628 | 1785 | 198 | 0 | 368 | 45 | 223 | 9
16000 | all | 100 | 8254 | 1659 | 4555 | 2040 | 1785 | 198 | 0 | 9 | 48 | 0 | 0
32000 | all | 1 | 4100 | 1453 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
32000 | all | 10 | 14920 | 1453 | 9782 | 3685 | 1785 | 198 | 569 | 9 | 96 | 1018 | 10
32000 | all | 50 | 15244 | 1453 | 8867 | 4924 | 1785 | 198 | 569 | 916 | 96 | 1350 | 10
32000 | all | 100 | 17596 | 1453 | 11360 | 4783 | 1785 | 198 | 569 | 917 | 111 | 1193 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 30776 | 1454 | 21797 | 7525 | 2591 | 198 | 1392 | 879 | 273 | 2182 | 10
64000 | all | 100 | 29462 | 1454 | 17764 | 10244 | 2591 | 198 | 1392 | 1660 | 315 | 4078 | 10
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16556 | 1453 | 9782 | 5321 | 2591 | 199 | 1392 | 9 | 96 | 1024 | 10
128000 | all | 50 | 61620 | 1453 | 50038 | 10129 | 2591 | 199 | 1392 | 9 | 603 | 5325 | 10
128000 | all | 100 | 34789 | 1453 | 20574 | 12762 | 2591 | 199 | 1392 | 3055 | 396 | 5119 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16552 | 1452 | 9782 | 5318 | 2591 | 200 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61602 | 1452 | 50038 | 10112 | 2591 | 200 | 1392 | 9 | 603 | 5307 | 10
200000 | all | 100 | 66006 | 1452 | 49383 | 15171 | 2591 | 200 | 1392 | 2869 | 702 | 7407 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15405 | 7552 | 4371 | 3482 | 1475 | 1655 | 0 | 156 | 27 | 169 | 0
32000 | all | 1 | 10777 | 7551 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
32000 | all | 10 | 18931 | 7551 | 6688 | 4692 | 1475 | 1657 | 0 | 470 | 57 | 1024 | 9
32000 | all | 50 | 16391 | 7551 | 4522 | 4318 | 1475 | 1657 | 0 | 910 | 36 | 231 | 9
32000 | all | 100 | 19820 | 7551 | 7284 | 4985 | 1475 | 1657 | 0 | 883 | 51 | 910 | 9
64000 | all | 1 | 12170 | 7550 | 73 | 4547 | 1475 | 1658 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 24760 | 7550 | 11554 | 5656 | 1475 | 1658 | 1392 | 9 | 96 | 1016 | 10
64000 | all | 50 | 36364 | 7550 | 19097 | 9717 | 1475 | 1658 | 1392 | 1801 | 291 | 3090 | 10
64000 | all | 100 | 35636 | 7550 | 19295 | 8791 | 1475 | 1658 | 1392 | 1820 | 267 | 2169 | 10
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26112 | 7552 | 11554 | 7006 | 2281 | 2192 | 1392 | 9 | 96 | 1026 | 10
128000 | all | 50 | 40899 | 7552 | 21692 | 11655 | 2281 | 2192 | 1392 | 1053 | 426 | 4301 | 10
128000 | all | 100 | 68538 | 7552 | 44581 | 16405 | 2281 | 2192 | 1392 | 3093 | 690 | 6747 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26081 | 7551 | 11534 | 6996 | 2281 | 2192 | 1392 | 9 | 96 | 1016 | 10
200000 | all | 50 | 37697 | 7551 | 18384 | 11762 | 2281 | 2192 | 1392 | 2315 | 288 | 3284 | 10
200000 | all | 100 | 104148 | 7551 | 78508 | 18089 | 2281 | 2192 | 1392 | 2315 | 930 | 8969 | 10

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
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 44, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 24 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 24 of 24 (0 notice); all@32k 100 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
