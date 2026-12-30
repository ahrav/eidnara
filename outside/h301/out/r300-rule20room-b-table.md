
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2573 (16%) | 36/50 | 40/43 | 42/44 | 3664, 3526, 4304 | 7, fold (3t, 2r) | mark | 7, summary | mark | 0 (0) | 0 | 1 (7) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4603 (14%) | 34/58 | 45/48 | 51/40 | 5689, 8270, 8084 | 16, fold (5t, 7r) | mark | 64, summary | mark | 0 (0) | 0 | 4055 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 6767 (11%) | 41/51 | 37/59 | 50/46 | 7861, 13.7k, 16.8k | 35, harness (18t, 18r) | mark | 74, summary | mark | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3153 (20%) | 34/17 | - | - | 5307, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 6 (0) | 9 | 4096 (0) | dead: 6 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4762 (15%) | 36/24 | 34/33 | 37/21 | 6782, 7552, 6508 | 8, fold (3t, 2r) | nothing | 16, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 8454 (13%) | 33/40 | 40/41 | 40/40 | 9540, 16.6k, 15.0k | 20, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8845 | 1462 | 3553 | 3829 | 40% | 43% | 3.6 | 3.8 | 10 | 52 | 7 | 229 | 11661 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17782 | 1453 | 7661 | 8669 | 43% | 49% | 8.6 | 8.7 | 37 | 36 | 0 | 229 | 23618 (74%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 31216 | 1457 | 13229 | 16530 | 42% | 53% | 21.7 | 15.2 | 85 | 11 | 1 | 231 | 47424 (74%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 6 | 14194 | 7552 | 3882 | 2760 | 27% | 19% | 2.3 | 2.5 | 0 | 5 | 0 | 27 | 17630 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20655 | 7551 | 7001 | 6103 | 34% | 30% | 4.8 | 5.2 | 33 | 43 | 0 | 227 | 24263 (76%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 36131 | 7550 | 14230 | 14351 | 39% | 40% | 14.4 | 11.8 | 85 | 26 | 0 | 230 | 43213 (68%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 6129 | 1453 | 73 | 4603 | 2591 | 198 | 1792 | 9 | 3 | 0 | 10
16000 | all | 1 | 4100 | 1454 | 73 | 2573 | 1785 | 198 | 568 | 9 | 3 | 0 | 10
16000 | all | 10 | 10218 | 1454 | 5100 | 3664 | 1785 | 198 | 568 | 37 | 54 | 1012 | 10
16000 | all | 50 | 8809 | 1454 | 3829 | 3526 | 1785 | 198 | 568 | 702 | 36 | 227 | 10
16000 | all | 100 | 10313 | 1454 | 4555 | 4304 | 1785 | 198 | 568 | 171 | 48 | 1524 | 10
32000 | all | 1 | 6129 | 1453 | 73 | 4603 | 2591 | 198 | 1792 | 9 | 3 | 0 | 10
32000 | all | 10 | 16924 | 1453 | 9782 | 5689 | 2591 | 198 | 1792 | 9 | 96 | 993 | 10
32000 | all | 50 | 18584 | 1453 | 8861 | 8270 | 2591 | 198 | 1792 | 1638 | 102 | 1939 | 10
32000 | all | 100 | 15801 | 1453 | 6264 | 8084 | 2591 | 198 | 1792 | 1689 | 57 | 1747 | 10
64000 | all | 1 | 8294 | 1454 | 73 | 6767 | 2591 | 199 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 19097 | 1454 | 9782 | 7861 | 2591 | 199 | 3955 | 9 | 96 | 1001 | 10
64000 | all | 50 | 37421 | 1454 | 22261 | 13706 | 2591 | 199 | 3955 | 3716 | 315 | 2920 | 10
64000 | all | 100 | 33568 | 1454 | 15295 | 16819 | 2591 | 199 | 3955 | 4480 | 267 | 5317 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12386 | 7551 | 73 | 4762 | 1475 | 1658 | 1607 | 9 | 3 | 0 | 10
16000 | all | 1 | 10778 | 7552 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15585 | 7552 | 2726 | 5307 | 1475 | 1657 | 0 | 2157 | 18 | 0 | 0
32000 | all | 1 | 12386 | 7551 | 73 | 4762 | 1475 | 1658 | 1607 | 9 | 3 | 0 | 10
32000 | all | 10 | 18908 | 7551 | 4575 | 6782 | 1475 | 1658 | 1607 | 1773 | 36 | 223 | 10
32000 | all | 50 | 22378 | 7551 | 7275 | 7552 | 1475 | 1658 | 1607 | 798 | 66 | 1938 | 10
32000 | all | 100 | 17782 | 7551 | 3723 | 6508 | 1475 | 1658 | 1607 | 1734 | 24 | 0 | 10
64000 | all | 1 | 16077 | 7550 | 73 | 8454 | 2281 | 2196 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 28684 | 7550 | 11594 | 9540 | 2281 | 2196 | 3955 | 9 | 96 | 993 | 10
64000 | all | 50 | 40906 | 7550 | 16797 | 16559 | 2281 | 2196 | 3955 | 4415 | 255 | 3447 | 10
64000 | all | 100 | 37903 | 7550 | 15325 | 15028 | 2281 | 2196 | 3955 | 4577 | 189 | 1820 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 3 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 3 (all@16k 97 against 100).
- Pi, cells in which earlier text of the person's left a request: 3 of 3; what the person was shown at that turn: mark 3.
- Pi, of those, by the product's fold: 2 (shown: mark 2).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 3 of 3; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 3.
- Pi, answered turns whose request went out without the memory block, in the 3 cells with the block on: all@16k 0 of 97 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 3 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 10, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 3 (all@16k 6 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 3 of 3; what the person was shown at that turn: error (prompt too long) 1, nothing 2.
- OpenCode, of those, by the product's fold: 3 (shown: error (prompt too long) 1, nothing 2).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 3 of 3; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 3.
- OpenCode, answered turns whose request went out without the memory block, in the 3 cells with the block on: all@16k 6 of 6 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
