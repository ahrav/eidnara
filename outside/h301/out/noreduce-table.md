
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1335 (4%) | 12/80 | 27/66 | 22/73 | 1419, 4028, 3708 | 16, fold (3t, 2r) | mark | 23, summary | mark | - | 0 | 4096 (0) | 100
64000 | H | 1335 (2%) | 12/80 | 21/75 | 25/71 | 1419, 6327, 6558 | 34, fold (5t, 5r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4696 (7%) | 35/59 | 64/30 | 52/44 | 5811, 10.3k, 12.1k | 28, fold (5t, 5r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
64000 | H | 5589 (9%) | 26/53 | 30/58 | 33/54 | 5673, 10.8k, 11.0k | 23, fold (5t, 5r) | nothing | 51, summary | nothing | - | 0 | 8192 (0) | 100
64000 | all | 8868 (14%) | 38/44 | 41/46 | 53/31 | 9983, 15.1k, 16.0k | 18, fold (3t, 2r) | nothing | 26, summary | nothing | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 100 | 15273 | 960 | 3488 | 10824 | 23% | 71% | 10.6 | 11 | - | 36 | 0 | 200 | 18990 (59%)
64000 | H | 100 | 24547 | 960 | 4664 | 18923 | 19% | 77% | 18.3 | 18.9 | - | 17 | 0 | 200 | 36785 (57%)
64000 | all | 100 | 26170 | 959 | 10577 | 14634 | 40% | 56% | 14.3 | 14.6 | 29 | 20 | 0 | 220 | 37261 (58%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
64000 | H | 100 | 29596 | 4570 | 9564 | 15462 | 32% | 52% | 12.8 | 13 | - | 23 | 0 | 201 | 37928 (59%)
64000 | all | 100 | 31197 | 4571 | 14139 | 12486 | 45% | 40% | 10.4 | 10.6 | 29 | 35 | 0 | 221 | 38055 (59%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1 | 2368 | 960 | 73 | 1335 | 1314 | 0 | 0 | 9 | 3 | 0 | 9
64000 | all | 1 | 5728 | 959 | 73 | 4696 | 3282 | 0 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16552 | 959 | 9782 | 5811 | 3282 | 0 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 16099 | 959 | 4888 | 10252 | 3282 | 0 | 1392 | 5291 | 48 | 229 | 10
64000 | all | 100 | 23420 | 959 | 10375 | 12086 | 3282 | 0 | 1392 | 5407 | 90 | 1905 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
64000 | all | 1 | 13512 | 4571 | 73 | 8868 | 7454 | 0 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26108 | 4571 | 11554 | 9983 | 7454 | 0 | 1392 | 9 | 96 | 1022 | 10
64000 | all | 50 | 36530 | 4571 | 16856 | 15103 | 7454 | 0 | 1392 | 4311 | 141 | 1795 | 10
64000 | all | 100 | 29980 | 4571 | 9383 | 16026 | 7454 | 0 | 1392 | 5395 | 69 | 1706 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 3 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 3 (none).
- Pi, cells in which earlier text of the person's left a request: 3 of 3; what the person was shown at that turn: mark 3.
- Pi, of those, by the product's fold: 3 (shown: mark 3).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 3 of 3; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 3.
- Pi, answered turns whose request went out without the memory block, in the 1 cells with the block on: all@64k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 2 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 0 (none).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 0 of 2 (none).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: nothing 2.
- OpenCode, of those, by the product's fold: 2 (shown: nothing 2).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 1 cells with the block on: all@64k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
