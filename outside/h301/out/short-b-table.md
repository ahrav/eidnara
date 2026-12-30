
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | H | 842 (5%) | 17/64 | 24/58 | 25/56 | 1332, 2042, 1973 | 8, fold (3t, 2r) | mark | 29, summary | mark | - | 0 | 1348 (0) | 100
16000 | all | 4203 (26%) | 47/39 | 57/26 | 59/25 | 4914, 4904, 5285 | 6, fold (3t, 2r) | mark | 11, block 29 to 0 | notice (memory does not fit) | 2 (1) | 0 | 1 (12) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | H | 843 (3%) | 8/80 | 16/76 | 18/74 | 927, 3117, 3299 | 20, fold (3t, 7r) | mark | 70, summary | mark | - | 0 | 4096 (0) | 100
32000 | all | 4203 (13%) | 32/59 | 53/38 | 44/48 | 5318, 7909, 7798 | 12, fold (3t, 6r) | mark | 68, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | H | 843 (1%) | 8/80 | 4/94 | 8/87 | 927, 1941, 2911 | 55, fold (50t, 50r) | mark | none | - | - | 0 | 78 (1) | 100
64000 | all | 4201 (7%) | 32/59 | 24/71 | 37/59 | 5312, 7519, 11.5k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | H | 842 (1%) | 8/80 | 4/94 | 7/91 | 926, 1940, 4227 | 56, fold (20t, 47r) | mark | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4203 (3%) | 32/59 | 16/81 | 39/57 | 5310, 10.1k, 14.0k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | H | 842 (0%) | 8/80 | 4/94 | 11/85 | 926, 1940, 5240 | 74, fold (38t, 67r) | mark | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4203 (2%) | 32/59 | 16/81 | 23/75 | 5320, 10.1k, 15.2k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | H | 2608 (16%) | 19/33 | - | - | 2878, -, - | 7, fold (3t, 2r) | error (prompt too long) | none | - | - | 20 | 4096 (0) | dead: 21 answered, last 36
16000 | all | 5888 (37%) | - | - | - | -, -, - | 4, fold (3t, 2r) | error (prompt too long) | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | H | 2608 (8%) | 19/32 | 25/36 | 28/28 | 2873, 4904, 4811 | 8, fold (3t, 2r) | nothing | 42, summary | nothing | - | 0 | 4096 (0) | 100
32000 | all | 5889 (18%) | 36/24 | 40/24 | 43/16 | 6823, 8434, 7990 | 5, fold (3t, 2r) | nothing | 42, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | H | 2610 (4%) | 12/53 | 17/60 | 22/57 | 2694, 5310, 7779 | 23, fold (5t, 16r) | nothing | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5889 (9%) | 27/44 | 31/48 | 34/45 | 7008, 11.4k, 11.6k | 18, fold (3t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | H | 2608 (2%) | 12/53 | 14/63 | 17/68 | 2692, 4579, 8775 | 44, fold (10t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5886 (5%) | 27/44 | 28/53 | 25/64 | 6989, 11.6k, 17.4k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | H | 2609 (1%) | 12/53 | 19/57 | 8/84 | 2693, 5811, 7258 | 49, fold (25t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 31/49 | 17/75 | 6997, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | H | 100 | 8066 | 1454 | 1884 | 4728 | 23% | 59% | 4.4 | 4.8 | - | 39 | 0 | 200 | 10323 (65%)
16000 | all | 98 | 9903 | 1463 | 5151 | 3289 | 52% | 33% | 3.9 | 3.2 | 28.4 | 63 | 16 | 242 | 11731 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | H | 100 | 15879 | 1453 | 2566 | 11859 | 16% | 75% | 15.5 | 10.9 | - | 36 | 0 | 209 | 22155 (69%)
32000 | all | 100 | 16305 | 1453 | 7147 | 7705 | 44% | 47% | 8.7 | 7.6 | 29 | 38 | 0 | 229 | 19232 (60%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | H | 100 | 27444 | 1454 | 2007 | 23984 | 7% | 87% | 27.5 | 22.8 | - | 2 | 1 | 212 | 59626 (93%)
64000 | all | 100 | 28474 | 1457 | 8119 | 18897 | 29% | 66% | 26.2 | 17 | 29 | 9 | 1 | 231 | 47280 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | H | 100 | 35896 | 1453 | 2418 | 32025 | 7% | 89% | 41.5 | 29.4 | - | 3 | 0 | 209 | 64939 (51%)
128000 | all | 100 | 43171 | 1453 | 9493 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78179 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | H | 100 | 38302 | 1452 | 2586 | 34264 | 7% | 89% | 40.2 | 32.4 | - | 1 | 0 | 209 | 78039 (39%)
200000 | all | 100 | 45694 | 1452 | 9911 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82911 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | H | 21 | 14851 | 7552 | 3335 | 3964 | 22% | 27% | 9.1 | 3 | - | 18 | 0 | 80 | 17581 (110%)
16000 | all | 2 | 14823 | 7552 | 5896 | 1375 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 12 | 17488 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | H | 100 | 18257 | 7551 | 4444 | 6262 | 24% | 34% | 5.2 | 5.2 | - | 48 | 0 | 208 | 20121 (63%)
32000 | all | 100 | 20948 | 7551 | 8178 | 5218 | 39% | 25% | 5.1 | 4.2 | 29 | 49 | 0 | 221 | 23987 (75%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | H | 100 | 29703 | 7550 | 5084 | 17069 | 17% | 57% | 26 | 11.9 | - | 26 | 0 | 210 | 37358 (58%)
64000 | all | 100 | 30883 | 7550 | 9982 | 13351 | 32% | 43% | 14 | 10.9 | 29 | 32 | 0 | 230 | 38414 (60%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | H | 100 | 44412 | 7552 | 4628 | 32232 | 10% | 73% | 39.9 | 24.2 | - | 5 | 0 | 210 | 79449 (62%)
128000 | all | 100 | 49386 | 7552 | 11732 | 30102 | 24% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 77914 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | H | 100 | 51029 | 7551 | 4861 | 38617 | 10% | 76% | 37.5 | 31.3 | - | 2 | 0 | 210 | 92919 (46%)
200000 | all | 100 | 56721 | 7551 | 11901 | 37268 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104266 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1 | 2369 | 1453 | 73 | 843 | 623 | 199 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 5730 | 1454 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 10 | 10482 | 1454 | 4114 | 4914 | 2591 | 198 | 1392 | 471 | 36 | 225 | 1
16000 | all | 50 | 8623 | 1454 | 2265 | 4904 | 2591 | 198 | 1392 | 453 | 33 | 227 | 10
16000 | all | 100 | 8997 | 1454 | 2258 | 5285 | 2591 | 198 | 1392 | 1091 | 12 | 0 | 1
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16553 | 1453 | 9782 | 5318 | 2591 | 198 | 1392 | 9 | 96 | 1022 | 10
32000 | all | 50 | 15012 | 1453 | 5650 | 7909 | 2591 | 198 | 1392 | 2353 | 60 | 1305 | 10
32000 | all | 100 | 17695 | 1453 | 8444 | 7798 | 2591 | 198 | 1392 | 2324 | 90 | 1193 | 10
64000 | all | 1 | 5728 | 1454 | 73 | 4201 | 2591 | 196 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16548 | 1454 | 9782 | 5312 | 2591 | 196 | 1392 | 9 | 96 | 1018 | 10
64000 | all | 50 | 30770 | 1454 | 21797 | 7519 | 2591 | 196 | 1392 | 879 | 273 | 2178 | 10
64000 | all | 100 | 31177 | 1454 | 18241 | 11482 | 2591 | 196 | 1392 | 2895 | 315 | 4092 | 1
128000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16545 | 1453 | 9782 | 5310 | 2591 | 198 | 1392 | 9 | 96 | 1014 | 10
128000 | all | 50 | 61591 | 1453 | 50038 | 10100 | 2591 | 198 | 1392 | 9 | 603 | 5297 | 10
128000 | all | 100 | 36050 | 1453 | 20574 | 14023 | 2591 | 198 | 1392 | 4346 | 396 | 5090 | 10
200000 | all | 1 | 5728 | 1452 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16554 | 1452 | 9782 | 5320 | 2591 | 198 | 1392 | 9 | 96 | 1024 | 10
200000 | all | 50 | 61622 | 1452 | 50038 | 10132 | 2591 | 198 | 1392 | 9 | 603 | 5329 | 10
200000 | all | 100 | 66017 | 1452 | 49383 | 15182 | 2591 | 198 | 1392 | 2869 | 702 | 7420 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1 | 10232 | 7551 | 73 | 2608 | 395 | 2192 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 13513 | 7551 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 13513 | 7552 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
32000 | all | 1 | 13513 | 7551 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 18949 | 7551 | 4575 | 6823 | 2281 | 2194 | 1392 | 689 | 36 | 221 | 10
32000 | all | 50 | 20932 | 7551 | 4947 | 8434 | 2281 | 2194 | 1392 | 2305 | 36 | 225 | 1
32000 | all | 100 | 18441 | 7551 | 2900 | 7990 | 2281 | 2194 | 1392 | 2107 | 15 | 0 | 1
64000 | all | 1 | 13512 | 7550 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26112 | 7550 | 11554 | 7008 | 2281 | 2194 | 1392 | 9 | 96 | 1026 | 10
64000 | all | 50 | 36356 | 7550 | 17453 | 11353 | 2281 | 2194 | 1392 | 3166 | 237 | 2073 | 10
64000 | all | 100 | 34518 | 7550 | 15365 | 11603 | 2281 | 2194 | 1392 | 4585 | 135 | 1015 | 1
128000 | all | 1 | 13511 | 7552 | 73 | 5886 | 2281 | 2191 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26075 | 7552 | 11534 | 6989 | 2281 | 2191 | 1392 | 9 | 96 | 1010 | 10
128000 | all | 50 | 40856 | 7552 | 21664 | 11640 | 2281 | 2191 | 1392 | 1043 | 426 | 4297 | 10
128000 | all | 100 | 69502 | 7552 | 44515 | 17435 | 2281 | 2191 | 1392 | 4150 | 690 | 6721 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26102 | 7551 | 11554 | 6997 | 2281 | 2193 | 1392 | 9 | 96 | 1016 | 10
200000 | all | 50 | 37738 | 7551 | 18410 | 11777 | 2281 | 2193 | 1392 | 2337 | 288 | 3276 | 10
200000 | all | 100 | 104266 | 7551 | 78634 | 18081 | 2281 | 2193 | 1392 | 2337 | 930 | 8938 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 10 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 10 (all@16k 98 against 100).
- Pi, cells in which earlier text of the person's left a request: 10 of 10; what the person was shown at that turn: mark 10.
- Pi, of those, by the product's fold: 9 (shown: mark 9).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 10 of 10; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 10.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 2 of 98 (1 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- Pi, cells with the block off in which the person was told that memory does not fit: 0 (none).
- OpenCode, cells in which no turn was answered: 0 of 10 (none); the harness alone at those windows answered -.
- OpenCode, cells that began and ended before turn 100: 2 (H@16k after 36, harness alone 100; all@16k after 2, harness alone 100).
- OpenCode, cells that answered fewer turns than the harness alone at the same window: 2 of 10 (H@16k 21 against 100; all@16k 2 against 100).
- OpenCode, cells in which earlier text of the person's left a request: 10 of 10; what the person was shown at that turn: error (prompt too long) 2, nothing 8.
- OpenCode, of those, by the product's fold: 10 (shown: error (prompt too long) 2, nothing 8).
- OpenCode, cells in which the person's text gave way before any part of Eidnara's: 10 of 10; cells in which a part of Eidnara's gave way first: 0 (none).
- OpenCode, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 10.
- OpenCode, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 0 of 2 (0 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
- OpenCode, cells with the block off in which the person was told that memory does not fit: 0 (none).
