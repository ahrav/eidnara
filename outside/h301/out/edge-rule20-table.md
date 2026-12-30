
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/87 | 0/82 | 0/83 | 0, 0, 0 | 15, harness (11t, 11r) | mark | none | - | - | 0 | 64 (1) | 100
20000 | all | 2985 (15%) | 43/44 | 45/43 | 37/47 | 4903, 5828, 3432 | 7, fold (3t, 2r) | mark | 8, summary | mark | 0 (0) | 0 | 2529 (0) | 100
24000 | bare | 0 (0%) | 0/87 | 0/86 | 0/86 | 0, 0, 0 | 19, harness (14t, 14r) | mark | none | - | - | 0 | 1 (2) | 100
24000 | all | 3396 (14%) | 45/43 | 47/42 | 45/45 | 5306, 6232, 6299 | 8, fold (3t, 2r) | mark | 9, summary | mark | 0 (0) | 0 | 4096 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/45 | 0/45 | 0/35 | 0, 0, 0 | 7, harness (5t, 5r) | mark | none | - | - | 0 | 4096 (0) | 100
20000 | all | 3152 (16%) | 26/19 | 27/19 | 26/18 | 3635, 3738, 3537 | 4, drop (3t, 2r) | nothing | 11, summary | nothing | 91 (0) | 0 | 4096 (0) | 91 (9 lost)
24000 | bare | 0 (0%) | 0/61 | 0/61 | 0/51 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 4096 (0) | 100
24000 | all | 3948 (16%) | 32/18 | 25/33 | 26/25 | 5003, 4561, 3997 | 5, fold (3t, 2r) | nothing | 6, summary | nothing | 0 (0) | 0 | 4096 (0) | 99 (1 lost)

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 10624 | 1954 | 0 | 8670 | 0% | 82% | 8.7 | 8.7 | - | 0 | 9 | 219 | 15810 (79%)
20000 | all | 100 | 10325 | 1454 | 4356 | 4515 | 42% | 44% | 4.2 | 4.5 | 19 | 42 | 0 | 226 | 13143 (66%)
24000 | bare | 100 | 12539 | 1934 | 0 | 10605 | 0% | 85% | 10.2 | 10.2 | - | 0 | 7 | 216 | 19860 (83%)
24000 | all | 100 | 11875 | 1454 | 5318 | 5102 | 45% | 43% | 4.8 | 5.2 | 29 | 42 | 0 | 226 | 15527 (65%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 12242 | 7579 | 0 | 4663 | 0% | 38% | 3.5 | 3.5 | - | 0 | 24 | 249 | 16388 (82%)
20000 | all | 91 | 13618 | 7552 | 3755 | 2312 | 28% | 17% | 1.4 | 2.2 | 0 | 89 | 0 | 221 | 14967 (75%)
24000 | bare | 100 | 15670 | 7579 | 0 | 8091 | 0% | 52% | 6.7 | 6.7 | - | 0 | 14 | 229 | 21701 (90%)
24000 | all | 99 | 16000 | 7570 | 4892 | 3538 | 31% | 22% | 2.4 | 3 | 15 | 58 | 0 | 221 | 18949 (79%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 4512 | 1454 | 73 | 2985 | 1785 | 196 | 982 | 9 | 3 | 0 | 10
20000 | all | 10 | 11438 | 1454 | 5081 | 4903 | 1785 | 196 | 982 | 854 | 54 | 1022 | 10
20000 | all | 50 | 12858 | 1454 | 5576 | 5828 | 1785 | 196 | 982 | 903 | 57 | 1895 | 10
20000 | all | 100 | 9302 | 1454 | 4416 | 3432 | 1785 | 196 | 982 | 417 | 42 | 0 | 10
24000 | all | 1 | 4923 | 1454 | 73 | 3396 | 1785 | 197 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 11841 | 1454 | 5081 | 5306 | 1785 | 197 | 1392 | 854 | 54 | 1014 | 10
24000 | all | 50 | 13262 | 1454 | 5576 | 6232 | 1785 | 197 | 1392 | 903 | 57 | 1888 | 10
24000 | all | 100 | 14017 | 1454 | 6264 | 6299 | 1785 | 197 | 1392 | 1062 | 57 | 1796 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
20000 | all | 10 | 13808 | 7552 | 2621 | 3635 | 1475 | 1656 | 0 | 421 | 24 | 50 | 9
20000 | all | 50 | 13887 | 7552 | 2597 | 3738 | 1475 | 1656 | 0 | 524 | 24 | 50 | 9
20000 | all | 100 | 13597 | 7552 | 2508 | 3537 | 1475 | 1656 | 0 | 385 | 12 | 0 | 9
24000 | all | 1 | 11574 | 7553 | 73 | 3948 | 1475 | 1654 | 797 | 9 | 3 | 0 | 10
24000 | all | 10 | 15540 | 7712 | 2825 | 5003 | 1475 | 1654 | 797 | 825 | 33 | 219 | 0
24000 | all | 50 | 18027 | 7553 | 5913 | 4561 | 1475 | 1654 | 797 | 355 | 45 | 225 | 10
24000 | all | 100 | 15371 | 7553 | 3821 | 3997 | 1475 | 1654 | 797 | 37 | 24 | 0 | 10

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
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 2 of 2 (all@20k 91 against 100; all@24k 99 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: nothing 2.
- OpenCode, of those, by the product's fold: 1 (shown: nothing 1).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 91 of 91 (0 notice); all@24k 0 of 99 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
