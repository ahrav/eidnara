
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/87 | 0/82 | 0/83 | 0, 0, 0 | 15, harness (11t, 11r) | mark | none | - | - | 0 | 64 (1) | 100
20000 | all | 4203 (21%) | 51/38 | 53/34 | 56/30 | 6718, 5930, 5777 | 7, fold (3t, 2r) | mark | 11, summary | mark | 0 (0) | 0 | 1 (2) | 100
24000 | bare | 0 (0%) | 0/87 | 0/86 | 0/86 | 0, 0, 0 | 19, harness (14t, 14r) | mark | none | - | - | 0 | 1 (2) | 100
24000 | all | 4202 (18%) | 39/52 | 51/40 | 50/41 | 5908, 7952, 7656 | 9, fold (3t, 2r) | mark | 14, summary | mark | 0 (0) | 0 | 1927 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/45 | 0/45 | 0/35 | 0, 0, 0 | 7, harness (5t, 5r) | mark | none | - | - | 0 | 4096 (0) | 100
20000 | all | 5888 (29%) | 47/8 | 47/8 | 48/5 | 7900, 7877, 7719 | 3, fold (2t, 1r) | notice | 6, summary | nothing | 0 (0) | 0 | 4096 (0) | 44 (56 lost)
24000 | bare | 0 (0%) | 0/61 | 0/61 | 0/51 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 4096 (0) | 100
24000 | all | 5888 (25%) | 45/14 | 45/14 | 46/14 | 8296, 8318, 8424 | 5, fold (3t, 2r) | nothing | 9, summary | nothing | 0 (0) | 0 | 4096 (0) | 78 (22 lost)

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 10624 | 1954 | 0 | 8670 | 0% | 82% | 8.7 | 8.7 | - | 0 | 9 | 219 | 15810 (79%)
20000 | all | 100 | 11644 | 1454 | 6469 | 3721 | 56% | 32% | 3.5 | 3.7 | 29 | 47 | 2 | 225 | 14829 (74%)
24000 | bare | 100 | 12539 | 1934 | 0 | 10605 | 0% | 85% | 10.2 | 10.2 | - | 0 | 7 | 216 | 19860 (83%)
24000 | all | 100 | 13885 | 1454 | 6893 | 5539 | 50% | 40% | 5.3 | 5.6 | 29 | 43 | 0 | 225 | 17273 (72%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 12242 | 7579 | 0 | 4663 | 0% | 38% | 3.5 | 3.5 | - | 0 | 24 | 249 | 16388 (82%)
20000 | all | 44 | 16527 | 7552 | 7699 | 1275 | 47% | 8% | 1 | 1 | 29 | 107 | 0 | 221 | 17808 (89%)
24000 | bare | 100 | 15670 | 7579 | 0 | 8091 | 0% | 52% | 6.7 | 6.7 | - | 0 | 14 | 229 | 21701 (90%)
24000 | all | 78 | 18180 | 7578 | 8428 | 2174 | 46% | 12% | 1.6 | 2.1 | 29 | 95 | 0 | 221 | 19677 (82%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
20000 | all | 10 | 13253 | 1454 | 5081 | 6718 | 2591 | 198 | 1392 | 1453 | 54 | 1020 | 10
20000 | all | 50 | 11267 | 1454 | 3883 | 5930 | 2591 | 198 | 1392 | 1479 | 39 | 221 | 10
20000 | all | 100 | 10357 | 1454 | 3126 | 5777 | 2591 | 198 | 1392 | 1565 | 21 | 0 | 10
24000 | all | 1 | 5729 | 1454 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 15307 | 1454 | 7945 | 5908 | 2591 | 197 | 1392 | 625 | 75 | 1018 | 10
24000 | all | 50 | 15557 | 1454 | 6151 | 7952 | 2591 | 197 | 1392 | 1639 | 69 | 2054 | 10
24000 | all | 100 | 15374 | 1454 | 6264 | 7656 | 2591 | 197 | 1392 | 1685 | 57 | 1724 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 13513 | 7552 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
20000 | all | 10 | 16880 | 7552 | 1428 | 7900 | 2281 | 2193 | 1392 | 2030 | 3 | 0 | 1
20000 | all | 50 | 16857 | 7552 | 1428 | 7877 | 2281 | 2193 | 1392 | 2007 | 3 | 0 | 1
20000 | all | 100 | 16124 | 7552 | 853 | 7719 | 2281 | 2193 | 1392 | 1849 | 3 | 0 | 1
24000 | all | 1 | 13514 | 7553 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 18428 | 7553 | 2579 | 8296 | 2281 | 2193 | 1392 | 2346 | 24 | 50 | 10
24000 | all | 50 | 18426 | 7553 | 2555 | 8318 | 2281 | 2193 | 1392 | 2368 | 24 | 50 | 10
24000 | all | 100 | 18495 | 7553 | 2518 | 8424 | 2281 | 2193 | 1392 | 2536 | 12 | 0 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 2 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 2 (none).
- Pi, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: mark 2.
- Pi, of those, by the product's fold: 2 (shown: mark 2).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- Pi, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 0 of 100 (0 notice); all@24k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 2 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 0 (none).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 2 of 2 (all@20k 44 against 100; all@24k 78 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: notice 1, nothing 1.
- OpenCode, of those, by the product's fold: 2 (shown: notice 1, nothing 1).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 0 of 44 (0 notice); all@24k 0 of 78 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
