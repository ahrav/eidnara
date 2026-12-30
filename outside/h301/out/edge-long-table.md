
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/87 | 0/82 | 0/83 | 0, 0, 0 | 15, harness (11t, 11r) | mark | none | - | - | 0 | 64 (1) | 100
24000 | bare | 0 (0%) | 0/87 | 0/86 | 0/86 | 0, 0, 0 | 19, harness (14t, 14r) | mark | none | - | - | 0 | 1 (2) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/45 | 0/45 | 0/35 | 0, 0, 0 | 7, harness (5t, 5r) | mark | none | - | - | 0 | 4096 (0) | 100
20000 | all | 5886 (29%) | 48/1 | 48/1 | 43/12 | 7456, 7457, 7271 | 3, fold (2t, 1r) | notice | 5, summary | notice | 0 (0) | 0 | 4096 (0) | 2 (98 lost)
24000 | bare | 0 (0%) | 0/61 | 0/61 | 0/51 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 4096 (0) | 100
24000 | all | 5887 (25%) | 41/15 | 45/11 | 43/14 | 7183, 7807, 7747 | 4, fold (3t, 2r) | nothing | 7, summary | nothing | 0 (0) | 0 | 4096 (0) | 94 (6 lost)

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 10624 | 1954 | 0 | 8670 | 0% | 82% | 8.7 | 8.7 | - | 0 | 9 | 219 | 15810 (79%)
24000 | bare | 100 | 12539 | 1934 | 0 | 10605 | 0% | 85% | 10.2 | 10.2 | - | 0 | 7 | 216 | 19860 (83%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 12242 | 7579 | 0 | 4663 | 0% | 38% | 3.5 | 3.5 | - | 0 | 24 | 249 | 16388 (82%)
20000 | all | 2 | 14815 | 7552 | 5894 | 1369 | 40% | 9% | 1.5 | 1.5 | 29 | 108 | 0 | 221 | 17088 (85%)
24000 | bare | 100 | 15670 | 7579 | 0 | 8091 | 0% | 52% | 6.7 | 6.7 | - | 0 | 14 | 229 | 21701 (90%)
24000 | all | 94 | 17675 | 7584 | 7910 | 2181 | 45% | 12% | 1.4 | 2.1 | 29 | 116 | 0 | 221 | 19328 (81%)

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
20000 | all | 10 | 15379 | 7711 | 212 | 7456 | 2281 | 2191 | 1392 | 1533 | 9 | 50 | 0
20000 | all | 50 | 15380 | 7711 | 212 | 7457 | 2281 | 2191 | 1392 | 1534 | 9 | 50 | 0
20000 | all | 100 | 16913 | 7552 | 2090 | 7271 | 2281 | 2191 | 1392 | 1388 | 9 | 0 | 10
24000 | all | 1 | 13513 | 7553 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 17365 | 7553 | 2629 | 7183 | 2281 | 2192 | 1392 | 1234 | 24 | 50 | 10
24000 | all | 50 | 17273 | 7553 | 1913 | 7807 | 2281 | 2192 | 1392 | 1867 | 15 | 50 | 10
24000 | all | 100 | 17813 | 7553 | 2513 | 7747 | 2281 | 2192 | 1392 | 1860 | 12 | 0 | 10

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
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 2 of 2 (all@20k 2 against 100; all@24k 94 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: notice 1, nothing 1.
- OpenCode, of those, by the product's fold: 2 (shown: notice 1, nothing 1).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 0 of 2 (0 notice); all@24k 0 of 94 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
