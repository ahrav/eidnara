
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/87 | 0/82 | 0/83 | 0, 0, 0 | 15, harness (11t, 11r) | mark | none | - | - | 0 | 64 (1) | 100
20000 | all | 2988 (15%) | 40/46 | 42/42 | 49/39 | 4343, 3941, 5880 | 8, fold (3t, 2r) | mark | 8, summary | mark | 0 (0) | 0 | 815 (0) | 100
24000 | bare | 0 (0%) | 0/87 | 0/86 | 0/86 | 0, 0, 0 | 19, harness (14t, 14r) | mark | none | - | - | 0 | 1 (2) | 100
24000 | all | 3398 (14%) | 35/55 | 47/42 | 45/45 | 5104, 6253, 6325 | 9, fold (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 3013 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 0 (0%) | 0/45 | 0/45 | 0/35 | 0, 0, 0 | 7, harness (5t, 5r) | mark | none | - | - | 0 | 4096 (0) | 100
20000 | all | 3152 (16%) | 27/10 | 27/10 | 28/18 | 3239, 3239, 3868 | 4, drop (3t, 2r) | nothing | 10, summary | nothing | 89 (0) | 0 | 4096 (0) | 89 (11 lost)
24000 | bare | 0 (0%) | 0/61 | 0/61 | 0/51 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 4096 (0) | 100
24000 | all | 3949 (16%) | 32/18 | 29/27 | 26/24 | 4981, 4888, 3998 | 6, fold (3t, 2r) | nothing | 6, summary | nothing | 0 (0) | 0 | 4096 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 10624 | 1954 | 0 | 8670 | 0% | 82% | 8.7 | 8.7 | - | 0 | 9 | 219 | 15810 (79%)
20000 | all | 100 | 11118 | 1454 | 4764 | 4899 | 43% | 44% | 4.6 | 4.8 | 19 | 41 | 0 | 225 | 14856 (74%)
24000 | bare | 100 | 12539 | 1934 | 0 | 10605 | 0% | 85% | 10.2 | 10.2 | - | 0 | 7 | 216 | 19860 (83%)
24000 | all | 100 | 13007 | 1454 | 5625 | 5929 | 43% | 46% | 5.7 | 5.9 | 29 | 39 | 0 | 225 | 16658 (69%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | bare | 100 | 12242 | 7579 | 0 | 4663 | 0% | 38% | 3.5 | 3.5 | - | 0 | 24 | 249 | 16388 (82%)
20000 | all | 89 | 14043 | 7552 | 3917 | 2574 | 28% | 18% | 1.9 | 2.3 | 0 | 67 | 0 | 221 | 15802 (79%)
24000 | bare | 100 | 15670 | 7579 | 0 | 8091 | 0% | 52% | 6.7 | 6.7 | - | 0 | 14 | 229 | 21701 (90%)
24000 | all | 100 | 16213 | 7558 | 5256 | 3399 | 32% | 21% | 2.5 | 2.9 | 15 | 50 | 0 | 221 | 19176 (80%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 4515 | 1454 | 73 | 2988 | 1785 | 199 | 982 | 9 | 3 | 0 | 10
20000 | all | 10 | 10739 | 1454 | 4942 | 4343 | 1785 | 199 | 982 | 1090 | 48 | 229 | 10
20000 | all | 50 | 9278 | 1454 | 3883 | 3941 | 1785 | 199 | 982 | 703 | 39 | 223 | 10
20000 | all | 100 | 12050 | 1454 | 4716 | 5880 | 1785 | 199 | 982 | 1061 | 51 | 1801 | 1
24000 | all | 1 | 4925 | 1454 | 73 | 3398 | 1785 | 199 | 1392 | 9 | 3 | 0 | 10
24000 | all | 10 | 14503 | 1454 | 7945 | 5104 | 1785 | 199 | 1392 | 625 | 75 | 1018 | 10
24000 | all | 50 | 13283 | 1454 | 5576 | 6253 | 1785 | 199 | 1392 | 903 | 57 | 1907 | 10
24000 | all | 100 | 14037 | 1454 | 6258 | 6325 | 1785 | 199 | 1392 | 1069 | 63 | 1807 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
20000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
20000 | all | 10 | 11958 | 7552 | 1167 | 3239 | 1475 | 1656 | 0 | 37 | 12 | 50 | 9
20000 | all | 50 | 11958 | 7552 | 1167 | 3239 | 1475 | 1656 | 0 | 37 | 12 | 50 | 9
20000 | all | 100 | 13928 | 7552 | 2508 | 3868 | 1475 | 1656 | 0 | 716 | 12 | 0 | 9
24000 | all | 1 | 11575 | 7553 | 73 | 3949 | 1475 | 1655 | 797 | 9 | 3 | 0 | 10
24000 | all | 10 | 15416 | 7714 | 2721 | 4981 | 1475 | 1655 | 797 | 796 | 33 | 225 | 0
24000 | all | 50 | 17019 | 7553 | 4578 | 4888 | 1475 | 1655 | 797 | 690 | 36 | 225 | 10
24000 | all | 100 | 15268 | 7553 | 3717 | 3998 | 1475 | 1655 | 797 | 37 | 24 | 0 | 10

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
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 2 (all@20k 89 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 2 of 2; what the person was shown at that turn: nothing 2.
- OpenCode, of those, by the product's fold: 1 (shown: nothing 1).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 2 of 2; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 2.
- OpenCode, answered turns whose request went out without the memory block, in the 2 cells with the block on: all@20k 89 of 89 (0 notice); all@24k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
