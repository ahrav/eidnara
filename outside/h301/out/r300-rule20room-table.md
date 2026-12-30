
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2572 (16%) | 36/50 | 40/43 | 42/44 | 3647, 3525, 4303 | 7, fold (3t, 2r) | mark | 7, summary | mark | 0 (0) | 0 | 1 (7) | 97 (3 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4604 (14%) | 34/58 | 45/48 | 51/40 | 5690, 8273, 8085 | 16, fold (5t, 7r) | mark | 64, summary | mark | 0 (0) | 0 | 4054 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 6766 (11%) | 41/51 | 37/59 | 50/46 | 7848, 13.7k, 16.8k | 35, harness (18t, 18r) | mark | 74, summary | mark | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3151 (20%) | 34/18 | - | - | 5207, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 6 (0) | 9 | 4096 (0) | dead: 6 answered, last 10
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4762 (15%) | 36/24 | 34/33 | 33/26 | 6784, 7552, 6065 | 8, fold (3t, 2r) | nothing | 16, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 8451 (13%) | 33/40 | 38/43 | 39/43 | 9543, 14.8k, 16.3k | 20, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 97 | 8843 | 1462 | 3552 | 3829 | 40% | 43% | 3.6 | 3.8 | 10 | 52 | 7 | 229 | 11660 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17784 | 1453 | 7663 | 8669 | 43% | 49% | 8.6 | 8.7 | 37 | 36 | 0 | 229 | 23619 (74%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 31209 | 1457 | 13222 | 16530 | 42% | 53% | 21.7 | 15.2 | 85 | 11 | 1 | 231 | 47413 (74%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 6 | 14172 | 7552 | 3848 | 2772 | 27% | 20% | 2.7 | 2.5 | 0 | 5 | 0 | 27 | 17579 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20811 | 7551 | 7042 | 6218 | 34% | 30% | 5 | 5.3 | 33 | 41 | 0 | 227 | 24025 (75%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 35013 | 7550 | 14021 | 13443 | 40% | 38% | 12.9 | 11.2 | 85 | 28 | 0 | 230 | 43527 (68%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 6130 | 1453 | 73 | 4604 | 2591 | 199 | 1792 | 9 | 3 | 0 | 10
16000 | all | 1 | 4099 | 1454 | 73 | 2572 | 1785 | 197 | 568 | 9 | 3 | 0 | 10
16000 | all | 10 | 10201 | 1454 | 5100 | 3647 | 1785 | 197 | 568 | 37 | 54 | 996 | 10
16000 | all | 50 | 8808 | 1454 | 3829 | 3525 | 1785 | 197 | 568 | 702 | 36 | 227 | 10
16000 | all | 100 | 10312 | 1454 | 4555 | 4303 | 1785 | 197 | 568 | 171 | 48 | 1524 | 10
32000 | all | 1 | 6130 | 1453 | 73 | 4604 | 2591 | 199 | 1792 | 9 | 3 | 0 | 10
32000 | all | 10 | 16925 | 1453 | 9782 | 5690 | 2591 | 199 | 1792 | 9 | 96 | 993 | 10
32000 | all | 50 | 18587 | 1453 | 8861 | 8273 | 2591 | 199 | 1792 | 1638 | 102 | 1941 | 10
32000 | all | 100 | 15802 | 1453 | 6264 | 8085 | 2591 | 199 | 1792 | 1689 | 57 | 1747 | 10
64000 | all | 1 | 8293 | 1454 | 73 | 6766 | 2591 | 198 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 19084 | 1454 | 9782 | 7848 | 2591 | 198 | 3955 | 9 | 96 | 989 | 10
64000 | all | 50 | 37418 | 1454 | 22261 | 13703 | 2591 | 198 | 3955 | 3718 | 315 | 2916 | 10
64000 | all | 100 | 33561 | 1454 | 15295 | 16812 | 2591 | 198 | 3955 | 4474 | 267 | 5317 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12386 | 7551 | 73 | 4762 | 1475 | 1658 | 1607 | 9 | 3 | 0 | 10
16000 | all | 1 | 10776 | 7552 | 73 | 3151 | 1475 | 1655 | 0 | 9 | 3 | 0 | 9
16000 | all | 10 | 15538 | 7552 | 2779 | 5207 | 1475 | 1655 | 0 | 2059 | 18 | 0 | 0
32000 | all | 1 | 12386 | 7551 | 73 | 4762 | 1475 | 1658 | 1607 | 9 | 3 | 0 | 10
32000 | all | 10 | 18910 | 7551 | 4575 | 6784 | 1475 | 1658 | 1607 | 1773 | 36 | 225 | 10
32000 | all | 50 | 22378 | 7551 | 7275 | 7552 | 1475 | 1658 | 1607 | 798 | 66 | 1938 | 10
32000 | all | 100 | 18393 | 7551 | 4777 | 6065 | 1475 | 1658 | 1607 | 1279 | 36 | 0 | 10
64000 | all | 1 | 16074 | 7550 | 73 | 8451 | 2281 | 2193 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 28627 | 7550 | 11534 | 9543 | 2281 | 2193 | 3955 | 9 | 96 | 999 | 10
64000 | all | 50 | 39125 | 7550 | 16772 | 14803 | 2281 | 2193 | 3955 | 4349 | 195 | 1820 | 10
64000 | all | 100 | 41519 | 7550 | 17703 | 16266 | 2281 | 2193 | 3955 | 4164 | 195 | 3468 | 10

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
