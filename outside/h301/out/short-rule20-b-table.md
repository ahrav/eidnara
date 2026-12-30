
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2574 (16%) | 38/45 | 39/44 | 40/41 | 3344, 3421, 3111 | 6, fold (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 85 (0) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4203 (13%) | 32/59 | 50/39 | 42/50 | 5312, 7223, 7111 | 12, fold (3t, 6r) | mark | 50, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 24/71 | 37/59 | 5318, 7519, 11.3k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 39/57 | 5313, 10.1k, 13.9k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5318, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 23/28 | - | - | 3488, -, - | 6, fold (2t, 1r) | error (prompt too long) | none | - | 24 (0) | 25 | 4096 (0) | dead: 24 answered, last 44
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4545 (14%) | 31/26 | 34/25 | 32/28 | 5465, 6249, 6010 | 6, fold (3t, 2r) | nothing | 29, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5890 (9%) | 27/44 | 31/48 | 35/40 | 6999, 10.9k, 10.7k | 19, fold (3t, 7r) | nothing | 82, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 28/53 | 25/64 | 6999, 11.6k, 17.5k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5889 (3%) | 27/44 | 31/49 | 17/75 | 7000, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8763 | 1454 | 3547 | 3763 | 40% | 43% | 3 | 3.6 | 10 | 49 | 0 | 220 | 11587 (72%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 16269 | 1453 | 6752 | 8064 | 42% | 50% | 8.5 | 8.3 | 29 | 38 | 0 | 229 | 19229 (60%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 28454 | 1457 | 8099 | 18897 | 28% | 66% | 26.2 | 17 | 29 | 9 | 1 | 231 | 47292 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43158 | 1453 | 9480 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78167 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45685 | 1452 | 9902 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82893 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 24 | 15070 | 7552 | 4568 | 2950 | 30% | 20% | 3.8 | 2.6 | 0 | 20 | 0 | 92 | 17640 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 19071 | 7551 | 6309 | 5212 | 33% | 27% | 4.4 | 4.4 | 29 | 48 | 0 | 221 | 21446 (67%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 30988 | 7550 | 9862 | 13576 | 32% | 44% | 14.3 | 10.9 | 29 | 33 | 0 | 230 | 37988 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 49394 | 7552 | 11740 | 30102 | 24% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 77924 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56809 | 7551 | 11930 | 37328 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104442 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 4101 | 1454 | 73 | 2574 | 1785 | 198 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 8687 | 1454 | 3889 | 3344 | 1785 | 198 | 569 | 523 | 36 | 223 | 10
16000 | all | 50 | 8704 | 1454 | 3829 | 3421 | 1785 | 198 | 569 | 596 | 36 | 227 | 10
16000 | all | 100 | 7765 | 1454 | 3200 | 3111 | 1785 | 198 | 569 | 525 | 24 | 0 | 10
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16547 | 1453 | 9782 | 5312 | 2591 | 198 | 1392 | 9 | 96 | 1016 | 10
32000 | all | 50 | 14326 | 1453 | 5650 | 7223 | 2591 | 198 | 1392 | 1663 | 60 | 1309 | 10
32000 | all | 100 | 17008 | 1453 | 8444 | 7111 | 2591 | 198 | 1392 | 1639 | 90 | 1191 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 30770 | 1454 | 21797 | 7519 | 2591 | 198 | 1392 | 879 | 273 | 2176 | 10
64000 | all | 100 | 31031 | 1454 | 18241 | 11336 | 2591 | 198 | 1392 | 2781 | 315 | 4058 | 1
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16548 | 1453 | 9782 | 5313 | 2591 | 199 | 1392 | 9 | 96 | 1016 | 10
128000 | all | 50 | 61582 | 1453 | 50038 | 10091 | 2591 | 199 | 1392 | 9 | 603 | 5287 | 10
128000 | all | 100 | 35929 | 1453 | 20574 | 13902 | 2591 | 199 | 1392 | 4224 | 396 | 5090 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16552 | 1452 | 9782 | 5318 | 2591 | 200 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61606 | 1452 | 50038 | 10116 | 2591 | 200 | 1392 | 9 | 603 | 5311 | 10
200000 | all | 100 | 66010 | 1452 | 49383 | 15175 | 2591 | 200 | 1392 | 2869 | 702 | 7411 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12169 | 7551 | 73 | 4545 | 1475 | 1656 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15411 | 7552 | 4371 | 3488 | 1475 | 1655 | 0 | 156 | 27 | 175 | 0
32000 | all | 1 | 12169 | 7551 | 73 | 4545 | 1475 | 1656 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 17575 | 7551 | 4559 | 5465 | 1475 | 1656 | 1392 | 677 | 36 | 219 | 10
32000 | all | 50 | 18314 | 7551 | 4514 | 6249 | 1475 | 1656 | 1392 | 1455 | 36 | 225 | 10
32000 | all | 100 | 18884 | 7551 | 5323 | 6010 | 1475 | 1656 | 1392 | 1447 | 39 | 0 | 1
64000 | all | 1 | 13513 | 7550 | 73 | 5890 | 2281 | 2195 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26123 | 7550 | 11574 | 6999 | 2281 | 2195 | 1392 | 9 | 96 | 1016 | 10
64000 | all | 50 | 35290 | 7550 | 16792 | 10948 | 2281 | 2195 | 1392 | 2779 | 234 | 2057 | 10
64000 | all | 100 | 30402 | 7550 | 12179 | 10673 | 2281 | 2195 | 1392 | 3733 | 108 | 954 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26085 | 7552 | 11534 | 6999 | 2281 | 2191 | 1392 | 9 | 96 | 1020 | 10
128000 | all | 50 | 40854 | 7552 | 21664 | 11638 | 2281 | 2191 | 1392 | 1043 | 426 | 4295 | 10
128000 | all | 100 | 69523 | 7552 | 44515 | 17456 | 2281 | 2191 | 1392 | 4150 | 690 | 6742 | 10
200000 | all | 1 | 13513 | 7551 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26125 | 7551 | 11574 | 7000 | 2281 | 2194 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 37802 | 7551 | 18436 | 11815 | 2281 | 2194 | 1392 | 2359 | 288 | 3291 | 10
200000 | all | 100 | 104442 | 7551 | 78760 | 18131 | 2281 | 2194 | 1392 | 2359 | 930 | 8965 | 10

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
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 44, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 24 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 24 of 24 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
