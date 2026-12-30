
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2573 (16%) | 39/44 | 47/31 | 33/49 | 3441, 3104, 2617 | 6, drop (3t, 2r) | mark | 12, summary | mark | 0 (0) | 0 | 1 (2) | 100
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4604 (14%) | 34/58 | 44/48 | 51/40 | 5694, 8261, 8025 | 12, fold (3t, 2r) | mark | 16, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 6765 (11%) | 41/51 | 46/50 | 49/46 | 7855, 16.5k, 17.2k | 32, fold (5t, 17r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3153 (20%) | 35/17 | - | - | 5549, -, - | 7, fold (2t, 4r) | error (prompt too long) | none | - | 7 (0) | 8 | 4096 (0) | dead: 7 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4763 (15%) | 32/26 | 33/29 | 34/25 | 5807, 6501, 6336 | 6, fold (3t, 2r) | nothing | 7, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 8454 (13%) | 33/40 | 48/23 | 41/36 | 9538, 12.2k, 13.8k | 16, fold (3t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 100 | 8470 | 1458 | 3449 | 3563 | 41% | 42% | 3.2 | 3.7 | 10 | 49 | 2 | 227 | 11710 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 15801 | 1453 | 7274 | 7074 | 46% | 45% | 6.8 | 7.1 | 37 | 39 | 0 | 229 | 19961 (62%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 30698 | 1454 | 13286 | 15958 | 43% | 52% | 23 | 14.1 | 85 | 15 | 0 | 229 | 43386 (68%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 7 | 14300 | 7552 | 3932 | 2816 | 27% | 20% | 2.9 | 2.6 | 0 | 5 | 0 | 28 | 18015 (113%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 18765 | 7560 | 6592 | 4613 | 35% | 25% | 3.4 | 4 | 33 | 52 | 0 | 221 | 21686 (68%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 31757 | 7550 | 12686 | 11521 | 40% | 36% | 10.5 | 9.5 | 85 | 33 | 0 | 230 | 37821 (59%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 6130 | 1453 | 73 | 4604 | 2591 | 199 | 1792 | 9 | 3 | 0 | 10
16000 | all | 1 | 4100 | 1454 | 73 | 2573 | 1785 | 198 | 568 | 9 | 3 | 0 | 10
16000 | all | 10 | 8765 | 1454 | 3870 | 3441 | 1785 | 198 | 568 | 617 | 36 | 227 | 10
16000 | all | 50 | 6591 | 1454 | 2033 | 3104 | 1785 | 198 | 568 | 469 | 24 | 50 | 10
16000 | all | 100 | 7969 | 1454 | 3898 | 2617 | 1785 | 198 | 568 | 26 | 30 | 0 | 10
32000 | all | 1 | 6130 | 1453 | 73 | 4604 | 2591 | 199 | 1792 | 9 | 3 | 0 | 10
32000 | all | 10 | 16929 | 1453 | 9782 | 5694 | 2591 | 199 | 1792 | 9 | 96 | 997 | 10
32000 | all | 50 | 18581 | 1453 | 8867 | 8261 | 2591 | 199 | 1792 | 1638 | 96 | 1935 | 10
32000 | all | 100 | 15736 | 1453 | 6258 | 8025 | 2591 | 199 | 1792 | 1697 | 63 | 1673 | 10
64000 | all | 1 | 8292 | 1454 | 73 | 6765 | 2591 | 197 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 19091 | 1454 | 9782 | 7855 | 2591 | 197 | 3955 | 9 | 96 | 997 | 10
64000 | all | 50 | 35636 | 1454 | 17689 | 16493 | 2591 | 197 | 3955 | 4611 | 321 | 4808 | 10
64000 | all | 100 | 34931 | 1454 | 16230 | 17247 | 2591 | 197 | 3955 | 4589 | 294 | 5611 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12387 | 7551 | 73 | 4763 | 1475 | 1659 | 1607 | 9 | 3 | 0 | 10
16000 | all | 1 | 10778 | 7552 | 73 | 3153 | 1475 | 1657 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15743 | 7552 | 2642 | 5549 | 1475 | 1657 | 0 | 2157 | 30 | 221 | 9
32000 | all | 1 | 12387 | 7551 | 73 | 4763 | 1475 | 1659 | 1607 | 9 | 3 | 0 | 10
32000 | all | 10 | 17941 | 7551 | 4583 | 5807 | 1475 | 1659 | 1607 | 799 | 36 | 221 | 10
32000 | all | 50 | 19775 | 7551 | 5723 | 6501 | 1475 | 1659 | 1607 | 1482 | 45 | 223 | 10
32000 | all | 100 | 18456 | 7551 | 4569 | 6336 | 1475 | 1659 | 1607 | 1555 | 30 | 0 | 10
64000 | all | 1 | 16077 | 7550 | 73 | 8454 | 2281 | 2196 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 28682 | 7550 | 11594 | 9538 | 2281 | 2196 | 3955 | 9 | 96 | 991 | 10
64000 | all | 50 | 25543 | 7550 | 5776 | 12217 | 2281 | 2196 | 3955 | 3479 | 69 | 227 | 10
64000 | all | 100 | 33529 | 7550 | 12208 | 13771 | 2281 | 2196 | 3955 | 3607 | 99 | 1623 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 3 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 0 of 3 (none).
- Pi, cells in which earlier text of the person's left a request: 3 of 3; what the person was shown at that turn: mark 3.
- Pi, of those, by the product's fold: 2 (shown: mark 2).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 3 of 3; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 3.
- Pi, answered turns whose request went out without the memory block, in the 3 cells with the block on: all@16k 0 of 100 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 3 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 10, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 3 (all@16k 7 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 3 of 3; what the person was shown at that turn: error (prompt too long) 1, nothing 2.
- OpenCode, of those, by the product's fold: 3 (shown: error (prompt too long) 1, nothing 2).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 3 of 3; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 3.
- OpenCode, answered turns whose request went out without the memory block, in the 3 cells with the block on: all@16k 7 of 7 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
