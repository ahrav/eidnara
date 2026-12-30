
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | all | 2003 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2573 (16%) | 36/50 | 40/43 | 42/44 | 3673, 3532, 4437 | 7, fold (3t, 2r) | mark | 7, summary | mark | 0 (0) | 0 | 1 (7) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4204 (13%) | 32/59 | 41/52 | 50/40 | 5311, 8066, 7815 | 16, fold (5t, 7r) | mark | 35, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4203 (7%) | 32/59 | 33/63 | 48/48 | 5318, 11.6k, 17.6k | 38, harness (19t, 19r) | mark | 75, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 45/52 | 5321, 10.1k, 25.7k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 35/64 | 5318, 10.1k, 26.9k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | all | 3152 (39%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3152 (20%) | 34/18 | - | - | 5220, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 6 (0) | 9 | 4096 (0) | dead: 6 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4546 (14%) | 35/24 | 33/33 | 36/21 | 6571, 7430, 6394 | 8, fold (3t, 2r) | nothing | 16, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5888 (9%) | 27/44 | 38/43 | 38/38 | 6999, 14.3k, 12.1k | 22, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 35/48 | 36/55 | 6999, 15.6k, 29.1k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 43/40 | 26/68 | 7000, 19.8k, 29.8k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 287 | 6559 (82%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 5 | 16 | 7010 (88%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8892 | 1462 | 3592 | 3838 | 40% | 43% | 3.7 | 3.8 | 10 | 52 | 7 | 229 | 11719 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17068 | 1453 | 7254 | 8361 | 43% | 49% | 8.3 | 8.4 | 29 | 36 | 0 | 229 | 23285 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 30498 | 1457 | 11126 | 17914 | 36% | 59% | 24.8 | 16.1 | 29 | 9 | 1 | 231 | 47295 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 44914 | 1453 | 13282 | 30179 | 30% | 67% | 37.8 | 27.6 | 29 | 4 | 0 | 229 | 80341 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 48936 | 1452 | 13178 | 34305 | 27% | 70% | 39.9 | 32.3 | 29 | 2 | 0 | 229 | 83633 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | - | 0 | 149 | 305 | 9569 (120%)
8000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 11080 (139%)
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 6 | 14183 | 7552 | 3853 | 2778 | 27% | 20% | 2.7 | 2.5 | 0 | 5 | 0 | 27 | 17604 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20751 | 7551 | 7057 | 6143 | 34% | 30% | 4.9 | 5.2 | 29 | 44 | 0 | 226 | 24085 (75%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 33466 | 7550 | 11761 | 14155 | 35% | 42% | 13.4 | 11.7 | 29 | 27 | 0 | 230 | 42564 (67%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 53153 | 7552 | 15885 | 29716 | 30% | 56% | 37.8 | 22.5 | 29 | 9 | 0 | 230 | 82926 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 62075 | 7551 | 17344 | 37180 | 28% | 60% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 115809 (58%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 3531 | 1455 | 73 | 2003 | 1785 | 197 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 4100 | 1454 | 73 | 2573 | 1785 | 197 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 10227 | 1454 | 5100 | 3673 | 1785 | 197 | 569 | 37 | 54 | 1021 | 10
16000 | all | 50 | 8815 | 1454 | 3829 | 3532 | 1785 | 197 | 569 | 702 | 36 | 233 | 10
16000 | all | 100 | 10446 | 1454 | 4555 | 4437 | 1785 | 197 | 569 | 171 | 48 | 1657 | 10
32000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16546 | 1453 | 9782 | 5311 | 2591 | 199 | 1392 | 9 | 96 | 1014 | 10
32000 | all | 50 | 19712 | 1453 | 10193 | 8066 | 2591 | 199 | 1392 | 1754 | 117 | 2003 | 10
32000 | all | 100 | 15532 | 1453 | 6264 | 7815 | 2591 | 199 | 1392 | 1689 | 57 | 1877 | 10
64000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16554 | 1454 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 34801 | 1454 | 21767 | 11580 | 2591 | 198 | 1392 | 3966 | 303 | 3120 | 10
64000 | all | 100 | 36773 | 1454 | 17704 | 17615 | 2591 | 198 | 1392 | 5152 | 375 | 7897 | 10
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16556 | 1453 | 9782 | 5321 | 2591 | 199 | 1392 | 9 | 96 | 1024 | 10
128000 | all | 50 | 61616 | 1453 | 50038 | 10125 | 2591 | 199 | 1392 | 9 | 603 | 5321 | 10
128000 | all | 100 | 56501 | 1453 | 29375 | 25673 | 2591 | 199 | 1392 | 10881 | 549 | 10051 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16552 | 1452 | 9782 | 5318 | 2591 | 200 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 61600 | 1452 | 50038 | 10110 | 2591 | 200 | 1392 | 9 | 603 | 5305 | 10
200000 | all | 100 | 77639 | 1452 | 49302 | 26885 | 2591 | 200 | 1392 | 11585 | 783 | 10324 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
8000 | all | 1 | 10776 | 7551 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
16000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15561 | 7552 | 2789 | 5220 | 1475 | 1656 | 0 | 2071 | 18 | 0 | 0
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 18689 | 7551 | 4567 | 6571 | 1475 | 1657 | 1392 | 1770 | 36 | 231 | 10
32000 | all | 50 | 22242 | 7551 | 7261 | 7430 | 1475 | 1657 | 1392 | 794 | 66 | 2036 | 10
32000 | all | 100 | 17662 | 7551 | 3717 | 6394 | 1475 | 1657 | 1392 | 1836 | 24 | 0 | 10
64000 | all | 1 | 13511 | 7550 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26083 | 7550 | 11534 | 6999 | 2281 | 2193 | 1392 | 9 | 96 | 1018 | 10
64000 | all | 50 | 38062 | 7550 | 16236 | 14276 | 2281 | 2193 | 1392 | 4667 | 216 | 3517 | 10
64000 | all | 100 | 31762 | 7550 | 12112 | 12100 | 2281 | 2193 | 1392 | 4371 | 135 | 1718 | 10
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26085 | 7552 | 11534 | 6999 | 2281 | 2191 | 1392 | 9 | 96 | 1020 | 10
128000 | all | 50 | 44814 | 7552 | 21664 | 15598 | 2281 | 2191 | 1392 | 4243 | 426 | 5055 | 10
128000 | all | 100 | 81070 | 7552 | 44455 | 29063 | 2281 | 2191 | 1392 | 11146 | 750 | 11293 | 10
200000 | all | 1 | 13511 | 7551 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26085 | 7551 | 11534 | 7000 | 2281 | 2192 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 45638 | 7551 | 18333 | 19754 | 2281 | 2192 | 1392 | 9502 | 339 | 4038 | 10
200000 | all | 100 | 115809 | 7551 | 78457 | 29801 | 2281 | 2192 | 1392 | 9502 | 981 | 13443 | 10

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
