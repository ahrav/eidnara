
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | C | 4402 (28%) | 43/40 | 42/39 | 5/70 | 4392, 4392, 428 | 7, harness (3t, 3r) | mark | 61, block 29 to 0 | notice (memory does not fit) | 40 (1) | 0 | 1 (3) | 100
16000 | all | 6767 (42%) | 73/14 | 72/14 | 69/19 | 7996, 7820, 7821 | 4, fold (3t, 2r) | mark | 6, block 29 to 0 | notice (memory does not fit) | 5 (1) | 0 | 1 (30) | 60 (40 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | C | 4405 (14%) | 28/63 | 28/59 | 17/75 | 4405, 4395, 4395 | 22, harness (14t, 14r) | mark | none | - | 0 (0) | 0 | 46 (3) | 100
32000 | all | 6766 (21%) | 47/45 | 62/31 | 57/35 | 8449, 11.4k, 10.1k | 10, fold (3t, 2r) | mark | 15, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | C | 4402 (7%) | 28/63 | 13/82 | 10/85 | 4402, 4392, 4392 | 42, harness (22t, 22r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
64000 | all | 6765 (11%) | 41/51 | 47/49 | 51/44 | 7855, 17.1k, 16.3k | 32, fold (5t, 17r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | C | 5557 (35%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | 0 (0) | 0 | 4096 (0) | dead: 0 answered, last 0, loop@1
16000 | all | 8450 (53%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | C | 5557 (17%) | 23/47 | 27/37 | 9/46 | 5557, 5547, 1583 | 16, harness (11t, 11r) | mark | 13, block 29 to 0 | notice (memory does not fit) | 72 (1) | 0 | 4096 (0) | 100
32000 | all | 8450 (26%) | 48/20 | 47/20 | 49/14 | 11.2k, 10.9k, 10.2k | 5, fold (3t, 2r) | nothing | 12, summary | nothing | 0 (0) | 0 | 4096 (0) | 96 (4 lost)
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | C | 5558 (9%) | 23/47 | 13/69 | 13/69 | 5558, 5548, 5548 | 36, harness (25t, 25r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
64000 | all | 8450 (13%) | 33/40 | 50/22 | 48/29 | 9538, 13.2k, 15.6k | 16, fold (3t, 7r) | nothing | 40, summary | nothing | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | C | 100 | 9877 | 1946 | 2807 | 5124 | 28% | 52% | 5.2 | 5.2 | 51 | 0 | 35 | 273 | 11876 (74%)
16000 | all | 60 | 10735 | 1485 | 7465 | 1786 | 70% | 17% | 1.6 | 2.2 | 77.9 | 108 | 46 | 235 | 12523 (78%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | C | 100 | 19946 | 1897 | 4397 | 13652 | 22% | 68% | 13.4 | 13.4 | 85 | 0 | 6 | 215 | 27803 (87%)
32000 | all | 100 | 16935 | 1453 | 10029 | 5453 | 59% | 32% | 5.1 | 5.5 | 85 | 39 | 0 | 225 | 20110 (63%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | C | 100 | 32462 | 1761 | 4396 | 26305 | 14% | 81% | 26 | 26 | 85 | 0 | 3 | 206 | 47488 (74%)
64000 | all | 100 | 29612 | 1454 | 13146 | 15011 | 44% | 51% | 19.9 | 13.7 | 85 | 18 | 0 | 229 | 43384 (68%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | C | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 149 | 305 | 13500 (84%)
16000 | all | 0 | 0 | 0 | 0 | 0 | - | - | 0 | 0 | 0 | 0 | 0 | 6 | 16379 (102%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | C | 100 | 21911 | 7577 | 2694 | 11640 | 12% | 53% | 9.7 | 9.7 | 23.8 | 0 | 9 | 218 | 28619 (89%)
32000 | all | 96 | 22412 | 7551 | 11046 | 3814 | 49% | 17% | 3.2 | 3 | 85 | 49 | 0 | 221 | 25596 (80%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | C | 100 | 37742 | 7575 | 5552 | 24615 | 15% | 65% | 20.5 | 20.5 | 85 | 0 | 3 | 207 | 56538 (88%)
64000 | all | 100 | 31550 | 7550 | 13703 | 10297 | 43% | 33% | 9.1 | 8.7 | 85 | 35 | 0 | 230 | 37898 (59%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | C | 1 | 5931 | 1453 | 73 | 4405 | 231 | 200 | 3955 | 9 | 0 | 0 | 10
32000 | all | 1 | 8292 | 1453 | 73 | 6766 | 2591 | 198 | 3955 | 9 | 3 | 0 | 10
16000 | all | 1 | 8294 | 1454 | 73 | 6767 | 2591 | 199 | 3955 | 9 | 3 | 0 | 10
16000 | all | 10 | 11012 | 1454 | 1562 | 7996 | 2591 | 199 | 3955 | 1176 | 15 | 50 | 10
16000 | all | 50 | 10811 | 1454 | 1537 | 7820 | 2591 | 199 | 3955 | 1000 | 15 | 50 | 10
16000 | all | 100 | 11387 | 1454 | 2112 | 7821 | 2591 | 199 | 3955 | 1054 | 12 | 0 | 10
32000 | all | 1 | 8292 | 1453 | 73 | 6766 | 2591 | 198 | 3955 | 9 | 3 | 0 | 10
32000 | all | 10 | 17847 | 1453 | 7945 | 8449 | 2591 | 198 | 3955 | 625 | 75 | 995 | 10
32000 | all | 50 | 18493 | 1453 | 5647 | 11393 | 2591 | 198 | 3955 | 2667 | 63 | 1909 | 10
32000 | all | 100 | 17838 | 1453 | 6267 | 10118 | 2591 | 198 | 3955 | 1643 | 54 | 1667 | 10
64000 | all | 1 | 8292 | 1454 | 73 | 6765 | 2591 | 197 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 19091 | 1454 | 9782 | 7855 | 2591 | 197 | 3955 | 9 | 96 | 997 | 10
64000 | all | 50 | 36239 | 1454 | 17689 | 17096 | 2591 | 197 | 3955 | 5210 | 321 | 4812 | 10
64000 | all | 100 | 31795 | 1454 | 14073 | 16268 | 2591 | 197 | 3955 | 5449 | 231 | 3835 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | C | 1 | 13181 | 7551 | 73 | 5557 | 0 | 1583 | 3955 | 9 | 0 | 0 | 10
32000 | all | 1 | 16074 | 7551 | 73 | 8450 | 2281 | 2192 | 3955 | 9 | 3 | 0 | 10
16000 | all | 1 | 16075 | 7552 | 73 | 8450 | 2281 | 2192 | 3955 | 9 | 3 | 0 | 10
32000 | all | 1 | 16074 | 7551 | 73 | 8450 | 2281 | 2192 | 3955 | 9 | 3 | 0 | 10
32000 | all | 10 | 23500 | 7551 | 4724 | 11225 | 2281 | 2192 | 3955 | 2528 | 36 | 223 | 10
32000 | all | 50 | 23145 | 7551 | 4679 | 10915 | 2281 | 2192 | 3955 | 2216 | 36 | 225 | 10
32000 | all | 100 | 20741 | 7551 | 2953 | 10237 | 2281 | 2192 | 3955 | 1796 | 12 | 0 | 1
64000 | all | 1 | 16073 | 7550 | 73 | 8450 | 2281 | 2192 | 3955 | 9 | 3 | 0 | 10
64000 | all | 10 | 28602 | 7550 | 11514 | 9538 | 2281 | 2192 | 3955 | 9 | 96 | 995 | 10
64000 | all | 50 | 26489 | 7550 | 5736 | 13203 | 2281 | 2192 | 3955 | 4473 | 69 | 223 | 10
64000 | all | 100 | 32434 | 7550 | 9324 | 15560 | 2281 | 2192 | 3955 | 5451 | 96 | 1575 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 6 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 6 (all@16k 60 against 100).
- Pi, cells in which earlier text of the person's left a request: 6 of 6; what the person was shown at that turn: mark 6.
- Pi, of those, by the product's fold: 3 (shown: mark 3).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 6 of 6; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- Pi, answered turns whose request went out without the memory block, in the 6 cells with the block on: C@16k 40 of 100 (1 notice); all@16k 5 of 60 (1 notice); C@32k 0 of 100 (0 notice); all@32k 0 of 100 (0 notice); C@64k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 2 of 6 (C@16k, all@16k); the harness alone at those windows answered 100 of 100 at 16k.
- OpenCode, cells that began and ended before turn 100: 0 (none).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 3 of 6 (C@16k 0 against 100; all@16k 0 against 100; all@32k 96 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 6; what the person was shown at that turn: notice 1, mark 2, nothing 2.
- OpenCode, of those, by the product's fold: 2 (shown: nothing 2).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 4 of 5; cells in which a part of Eidnara's gave way first: 1 (C@32k).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 6.
- OpenCode, answered turns whose request went out without the memory block, in the 6 cells with the block on: C@16k 0 of 0 (0 notice); all@16k 0 of 0 (0 notice); C@32k 72 of 100 (1 notice); all@32k 0 of 96 (0 notice); C@64k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
