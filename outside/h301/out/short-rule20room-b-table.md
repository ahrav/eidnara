
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | all | 2573 (16%) | 40/44 | 40/44 | 46/33 | 3464, 3525, 3167 | 7, fold (3t, 2r) | mark | 13, summary | mark | 0 (0) | 0 | 1 (0) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | all | 4203 (13%) | 32/59 | 44/48 | 37/55 | 5310, 7201, 7044 | 16, fold (5t, 7r) | mark | 49, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 4201 (7%) | 32/59 | 24/71 | 36/59 | 5308, 7519, 12.2k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 40/56 | 5317, 10.1k, 14.1k | 52, fold (18t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5316, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | all | 3152 (20%) | - | - | - | -, -, - | 6, fold (3t, 2r) | error (prompt too long) | none | - | 20 (0) | 21 | 4096 (0) | dead: 20 answered, last 36
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | all | 4546 (14%) | 26/41 | 35/30 | 35/24 | 5881, 7831, 6542 | 8, fold (3t, 2r) | nothing | 56, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5890 (9%) | 27/44 | 31/47 | 33/47 | 6999, 11.1k, 12.5k | 22, fold (5t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 29/53 | 28/59 | 7005, 11.7k, 17.0k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 31/49 | 17/75 | 7001, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | all | 98 | 8987 | 1454 | 3645 | 3889 | 41% | 43% | 3.3 | 3.7 | 10 | 49 | 0 | 223 | 11578 (72%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | all | 100 | 17931 | 1453 | 6650 | 9829 | 37% | 55% | 10.7 | 9.6 | 29 | 35 | 0 | 229 | 23284 (73%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | all | 100 | 29801 | 1457 | 8216 | 20127 | 28% | 68% | 28.5 | 17.9 | 29 | 7 | 1 | 231 | 47282 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | all | 100 | 43507 | 1453 | 9591 | 32463 | 22% | 75% | 39.9 | 29.9 | 29 | 4 | 0 | 229 | 80637 (63%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | all | 100 | 45679 | 1452 | 9896 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 83637 (42%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | all | 20 | 15071 | 7552 | 4241 | 3278 | 28% | 22% | 4.5 | 2.9 | 0 | 16 | 0 | 75 | 17673 (110%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | all | 100 | 20944 | 7551 | 6944 | 6449 | 33% | 31% | 5.9 | 5.4 | 29 | 40 | 0 | 227 | 24694 (77%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | all | 100 | 34460 | 7550 | 10370 | 16539 | 30% | 48% | 20.8 | 12.7 | 29 | 23 | 0 | 230 | 42715 (67%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | all | 100 | 48758 | 7552 | 11676 | 29531 | 24% | 61% | 38 | 22.2 | 29 | 6 | 0 | 230 | 82796 (65%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | all | 100 | 56727 | 7551 | 11908 | 37268 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104266 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 4100 | 1454 | 73 | 2573 | 1785 | 197 | 569 | 9 | 3 | 0 | 10
16000 | all | 10 | 8769 | 1454 | 3851 | 3464 | 1785 | 197 | 569 | 636 | 36 | 231 | 10
16000 | all | 50 | 8881 | 1454 | 3902 | 3525 | 1785 | 197 | 569 | 702 | 39 | 223 | 10
16000 | all | 100 | 6918 | 1454 | 2297 | 3167 | 1785 | 197 | 569 | 600 | 15 | 0 | 1
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16545 | 1453 | 9782 | 5310 | 2591 | 198 | 1392 | 9 | 96 | 1014 | 10
32000 | all | 50 | 16536 | 1453 | 7882 | 7201 | 2591 | 198 | 1392 | 1874 | 75 | 1061 | 10
32000 | all | 100 | 18854 | 1453 | 10357 | 7044 | 2591 | 198 | 1392 | 1795 | 108 | 950 | 10
64000 | all | 1 | 5728 | 1454 | 73 | 4201 | 2591 | 196 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16544 | 1454 | 9782 | 5308 | 2591 | 196 | 1392 | 9 | 96 | 1014 | 10
64000 | all | 50 | 30770 | 1454 | 21797 | 7519 | 2591 | 196 | 1392 | 879 | 273 | 2178 | 10
64000 | all | 100 | 33539 | 1454 | 19923 | 12162 | 2591 | 196 | 1392 | 2676 | 378 | 4919 | 10
128000 | all | 1 | 5730 | 1453 | 73 | 4204 | 2591 | 199 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16552 | 1453 | 9782 | 5317 | 2591 | 199 | 1392 | 9 | 96 | 1020 | 10
128000 | all | 50 | 61586 | 1453 | 50038 | 10095 | 2591 | 199 | 1392 | 9 | 603 | 5291 | 10
128000 | all | 100 | 35635 | 1453 | 20066 | 14116 | 2591 | 199 | 1392 | 4441 | 381 | 5102 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16550 | 1452 | 9782 | 5316 | 2591 | 200 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 61592 | 1452 | 50038 | 10102 | 2591 | 200 | 1392 | 9 | 603 | 5297 | 10
200000 | all | 100 | 66016 | 1452 | 49383 | 15181 | 2591 | 200 | 1392 | 2869 | 702 | 7417 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 10777 | 7552 | 73 | 3152 | 1475 | 1656 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 12170 | 7551 | 73 | 4546 | 1475 | 1657 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 22811 | 7551 | 9379 | 5881 | 1475 | 1657 | 1392 | 258 | 75 | 1014 | 10
32000 | all | 50 | 22078 | 7551 | 6696 | 7831 | 1475 | 1657 | 1392 | 1974 | 60 | 1263 | 10
32000 | all | 100 | 18646 | 7551 | 4553 | 6542 | 1475 | 1657 | 1392 | 1978 | 30 | 0 | 10
64000 | all | 1 | 13513 | 7550 | 73 | 5890 | 2281 | 2195 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26123 | 7550 | 11574 | 6999 | 2281 | 2195 | 1392 | 9 | 96 | 1016 | 10
64000 | all | 50 | 35427 | 7550 | 16792 | 11085 | 2281 | 2195 | 1392 | 2908 | 234 | 2065 | 10
64000 | all | 100 | 37797 | 7550 | 17764 | 12483 | 2281 | 2195 | 1392 | 4165 | 264 | 2185 | 1
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26091 | 7552 | 11534 | 7005 | 2281 | 2191 | 1392 | 9 | 96 | 1026 | 10
128000 | all | 50 | 40878 | 7552 | 21664 | 11662 | 2281 | 2191 | 1392 | 1043 | 426 | 4319 | 10
128000 | all | 100 | 60147 | 7552 | 35622 | 16973 | 2281 | 2191 | 1392 | 4672 | 600 | 5827 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26106 | 7551 | 11554 | 7001 | 2281 | 2193 | 1392 | 9 | 96 | 1020 | 10
200000 | all | 50 | 37746 | 7551 | 18410 | 11785 | 2281 | 2193 | 1392 | 2337 | 288 | 3284 | 10
200000 | all | 100 | 104266 | 7551 | 78634 | 18081 | 2281 | 2193 | 1392 | 2337 | 930 | 8938 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 98 against 100).
- Pi, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: mark 5.
- Pi, of those, by the product's fold: 4 (shown: mark 4).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 98 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 5 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 1 (all@16k after 36, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 1 of 5 (all@16k 20 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 5 of 5; what the person was shown at that turn: error (prompt too long) 1, nothing 4.
- OpenCode, of those, by the product's fold: 5 (shown: error (prompt too long) 1, nothing 4).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 5 of 5; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 5.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 20 of 20 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
