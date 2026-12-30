
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/87 | 0/82 | 0/83 | 0, 0, 0 | 15, harness (11t, 11r) | mark | none | - | - | 0 | 64 (1) | 100
24000 | bare | 0 (0%) | 0/87 | 0/86 | 0/86 | 0, 0, 0 | 19, harness (14t, 14r) | mark | none | - | - | 0 | 1 (2) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/45 | 0/45 | 0/35 | 0, 0, 0 | 7, harness (5t, 5r) | mark | none | - | - | 0 | 4096 (0) | 100
20000 | all | 5887 (29%) | 49/1 | 49/1 | 43/12 | 7467, 7470, 7278 | 3, fold (2t, 1r) | notice | 5, summary | notice | 0 (0) | 0 | 4096 (0) | 2 (98 lost)
24000 | bare | 0 (0%) | 0/61 | 0/61 | 0/51 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 4096 (0) | 100
24000 | all | 5886 (25%) | 42/15 | 45/11 | 43/14 | 7309, 7804, 7738 | 4, fold (3t, 2r) | nothing | 7, summary | nothing | 0 (0) | 0 | 4096 (0) | 95 (5 lost)

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 10624 | 1954 | 0 | 8670 | 0% | 82% | 8.7 | 8.7 | - | 0 | 9 | 219 | 15810 (79%)
24000 | bare | 100 | 12539 | 1934 | 0 | 10605 | 0% | 85% | 10.2 | 10.2 | - | 0 | 7 | 216 | 19860 (83%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 12242 | 7579 | 0 | 4663 | 0% | 38% | 3.5 | 3.5 | - | 0 | 24 | 249 | 16388 (82%)
20000 | all | 2 | 14819 | 7552 | 5895 | 1372 | 40% | 9% | 1.5 | 1.5 | 29 | 106 | 0 | 221 | 17104 (86%)
24000 | bare | 100 | 15670 | 7579 | 0 | 8091 | 0% | 52% | 6.7 | 6.7 | - | 0 | 14 | 229 | 21701 (90%)
24000 | all | 95 | 17565 | 7580 | 7891 | 2094 | 45% | 12% | 1.5 | 1.9 | 29 | 115 | 0 | 221 | 19311 (80%)

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
20000 | all | 10 | 15392 | 7713 | 212 | 7467 | 2281 | 2192 | 1392 | 1543 | 9 | 50 | 0
20000 | all | 50 | 15395 | 7713 | 212 | 7470 | 2281 | 2192 | 1392 | 1546 | 9 | 50 | 0
20000 | all | 100 | 16923 | 7552 | 2093 | 7278 | 2281 | 2192 | 1392 | 1394 | 9 | 0 | 10
24000 | all | 1 | 13512 | 7553 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 17483 | 7553 | 2621 | 7309 | 2281 | 2191 | 1392 | 1361 | 24 | 50 | 10
24000 | all | 50 | 17265 | 7553 | 1908 | 7804 | 2281 | 2191 | 1392 | 1865 | 15 | 50 | 10
24000 | all | 100 | 17799 | 7553 | 2508 | 7738 | 2281 | 2191 | 1392 | 1852 | 12 | 0 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 0 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 0 (none).
- Pi, cells in which earlier text of the person's left a request: 0 of 0; what the person was shown at that turn: .
- Pi, of those, by the product's fold: 0 (shown: -).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 0 of 0; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 0.
- Pi, answered turns whose request went out without the memory block, in the 0 cells with the block on: .
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 2 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 0 (none).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 2 of 2 (all@20k 2 against 100; all@24k 95 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: notice 1, nothing 1.
- OpenCode, of those, by the product's fold: 2 (shown: notice 1, nothing 1).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 0 of 2 (0 notice); all@24k 0 of 95 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
