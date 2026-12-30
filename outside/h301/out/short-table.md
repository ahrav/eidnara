
## Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | H | 841 (5%) | 17/64 | 24/58 | 25/56 | 1331, 2041, 1972 | 8, fold (3t, 2r) | mark | 29, summary | mark | - | 0 | 1349 (0) | 100
16000 | all | 4202 (26%) | 47/39 | 57/26 | 59/25 | 4917, 4899, 5284 | 6, fold (3t, 2r) | mark | 11, block 29 to 0 | notice (memory does not fit) | 3 (1) | 0 | 1 (12) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | H | 842 (3%) | 8/80 | 19/73 | 18/74 | 926, 3283, 3298 | 20, fold (3t, 7r) | mark | 61, summary | mark | - | 0 | 4096 (0) | 100
32000 | all | 4203 (13%) | 32/59 | 53/38 | 44/48 | 5316, 7918, 7798 | 12, fold (3t, 6r) | mark | 68, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | H | 841 (1%) | 8/80 | 4/94 | 8/87 | 925, 1939, 2909 | 55, fold (50t, 50r) | mark | none | - | - | 0 | 80 (1) | 100
64000 | all | 4202 (7%) | 32/59 | 24/71 | 37/59 | 5313, 7522, 11.5k | 38, harness (19t, 19r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | H | 843 (1%) | 8/80 | 4/94 | 7/91 | 927, 1941, 4228 | 56, fold (20t, 47r) | mark | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4205 (3%) | 32/59 | 16/81 | 39/57 | 5320, 10.1k, 14.1k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | H | 845 (0%) | 8/80 | 4/94 | 11/85 | 929, 1943, 5243 | 74, fold (38t, 67r) | mark | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4205 (2%) | 32/59 | 16/81 | 23/75 | 5316, 10.1k, 15.1k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

## OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | H | 2608 (16%) | 19/33 | - | - | 2878, -, - | 7, fold (3t, 2r) | error (prompt too long) | none | - | - | 20 | 4096 (0) | dead: 21 answered, last 36
16000 | all | 5888 (37%) | - | - | - | -, -, - | 4, fold (3t, 2r) | error (prompt too long) | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | H | 2610 (8%) | 17/40 | 25/36 | 28/28 | 2897, 4926, 4829 | 9, fold (3t, 2r) | nothing | 42, summary | nothing | - | 0 | 4096 (0) | 100
32000 | all | 5888 (18%) | 36/24 | 40/24 | 43/16 | 6820, 8423, 7982 | 5, fold (3t, 2r) | nothing | 42, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | H | 2609 (4%) | 12/53 | 17/59 | 24/52 | 2693, 5377, 7647 | 22, fold (5t, 15r) | nothing | none | - | - | 0 | 8192 (0) | 100
64000 | all | 5889 (9%) | 27/44 | 31/48 | 34/44 | 7006, 11.4k, 11.8k | 18, fold (3t, 7r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | H | 2608 (2%) | 12/53 | 14/63 | 17/68 | 2692, 4579, 8775 | 44, fold (10t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 28/53 | 25/64 | 6998, 11.6k, 17.5k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | H | 2610 (1%) | 12/53 | 19/57 | 8/84 | 2694, 5837, 7284 | 49, fold (25t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5888 (3%) | 27/44 | 31/49 | 17/75 | 6999, 11.8k, 18.1k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

## Pi: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 234 | 11869 (74%)
16000 | H | 100 | 8096 | 1454 | 1883 | 4759 | 23% | 59% | 4.4 | 4.8 | - | 39 | 0 | 200 | 10322 (65%)
16000 | all | 98 | 9900 | 1464 | 5129 | 3307 | 52% | 33% | 4 | 3.2 | 28.1 | 63 | 16 | 242 | 11733 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 211 | 27886 (87%)
32000 | H | 100 | 15728 | 1453 | 2577 | 11698 | 16% | 74% | 14.7 | 10.9 | - | 36 | 0 | 209 | 22154 (69%)
32000 | all | 100 | 16308 | 1453 | 7149 | 7705 | 44% | 47% | 8.7 | 7.6 | 29 | 38 | 0 | 229 | 19231 (60%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 206 | 47395 (74%)
64000 | H | 100 | 27442 | 1454 | 2005 | 23984 | 7% | 87% | 27.5 | 22.8 | - | 2 | 1 | 212 | 59624 (93%)
64000 | all | 100 | 28473 | 1457 | 8118 | 18897 | 29% | 66% | 26.2 | 17 | 29 | 9 | 1 | 231 | 47293 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103154 (81%)
128000 | H | 100 | 35897 | 1453 | 2419 | 32025 | 7% | 89% | 41.5 | 29.4 | - | 3 | 0 | 209 | 64940 (51%)
128000 | all | 100 | 43216 | 1453 | 9538 | 32225 | 22% | 75% | 41 | 29.4 | 29 | 4 | 0 | 229 | 78273 (61%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 200 | 103153 (52%)
200000 | H | 100 | 38305 | 1452 | 2589 | 34264 | 7% | 89% | 40.2 | 32.4 | - | 1 | 0 | 209 | 78042 (39%)
200000 | all | 100 | 45662 | 1452 | 9879 | 34331 | 22% | 75% | 39.9 | 32.3 | 29 | 1 | 0 | 229 | 82855 (41%)

## OpenCode: the day as a whole (means over the requests on which a turn was answered)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | H | 21 | 14851 | 7552 | 3335 | 3964 | 22% | 27% | 9.1 | 3 | - | 18 | 0 | 80 | 17581 (110%)
16000 | all | 2 | 14823 | 7552 | 5896 | 1375 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 12 | 17488 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | H | 100 | 18236 | 7551 | 4467 | 6218 | 24% | 34% | 5.1 | 5.2 | - | 48 | 0 | 207 | 19784 (62%)
32000 | all | 100 | 20894 | 7551 | 8177 | 5166 | 39% | 25% | 5 | 4.1 | 29 | 49 | 0 | 221 | 23956 (75%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | H | 100 | 29227 | 7550 | 5111 | 16566 | 17% | 57% | 22.5 | 12.3 | - | 26 | 0 | 210 | 38284 (60%)
64000 | all | 100 | 30772 | 7550 | 9988 | 13235 | 32% | 43% | 14.3 | 10.7 | 29 | 31 | 0 | 230 | 37455 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | H | 100 | 44412 | 7552 | 4628 | 32232 | 10% | 73% | 39.9 | 24.2 | - | 5 | 0 | 210 | 79449 (62%)
128000 | all | 100 | 49450 | 7552 | 11751 | 30148 | 24% | 61% | 38.1 | 22.8 | 29 | 6 | 0 | 230 | 78014 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | H | 100 | 51105 | 7551 | 4875 | 38679 | 10% | 76% | 37.5 | 31.3 | - | 2 | 0 | 210 | 93071 (47%)
200000 | all | 100 | 56731 | 7551 | 11911 | 37268 | 21% | 66% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 104276 (52%)

## Pi: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1 | 2368 | 1453 | 73 | 842 | 623 | 198 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 5729 | 1454 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
16000 | all | 10 | 10485 | 1454 | 4114 | 4917 | 2591 | 197 | 1392 | 471 | 36 | 229 | 1
16000 | all | 50 | 8618 | 1454 | 2265 | 4899 | 2591 | 197 | 1392 | 453 | 33 | 223 | 10
16000 | all | 100 | 8996 | 1454 | 2258 | 5284 | 2591 | 197 | 1392 | 1091 | 12 | 0 | 1
32000 | all | 1 | 5729 | 1453 | 73 | 4203 | 2591 | 198 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 16551 | 1453 | 9782 | 5316 | 2591 | 198 | 1392 | 9 | 96 | 1020 | 10
32000 | all | 50 | 15021 | 1453 | 5650 | 7918 | 2591 | 198 | 1392 | 2353 | 60 | 1314 | 10
32000 | all | 100 | 17695 | 1453 | 8444 | 7798 | 2591 | 198 | 1392 | 2324 | 90 | 1193 | 10
64000 | all | 1 | 5729 | 1454 | 73 | 4202 | 2591 | 197 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 16549 | 1454 | 9782 | 5313 | 2591 | 197 | 1392 | 9 | 96 | 1018 | 10
64000 | all | 50 | 30773 | 1454 | 21797 | 7522 | 2591 | 197 | 1392 | 879 | 273 | 2180 | 10
64000 | all | 100 | 31169 | 1454 | 18241 | 11474 | 2591 | 197 | 1392 | 2895 | 315 | 4083 | 1
128000 | all | 1 | 5731 | 1453 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 16555 | 1453 | 9782 | 5320 | 2591 | 200 | 1392 | 9 | 96 | 1022 | 10
128000 | all | 50 | 61639 | 1453 | 50038 | 10148 | 2591 | 200 | 1392 | 9 | 603 | 5343 | 10
128000 | all | 100 | 36125 | 1453 | 20574 | 14098 | 2591 | 200 | 1392 | 4346 | 396 | 5163 | 10
200000 | all | 1 | 5730 | 1452 | 73 | 4205 | 2591 | 200 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 16550 | 1452 | 9782 | 5316 | 2591 | 200 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 61582 | 1452 | 50038 | 10092 | 2591 | 200 | 1392 | 9 | 603 | 5287 | 10
200000 | all | 100 | 65952 | 1452 | 49383 | 15117 | 2591 | 200 | 1392 | 2869 | 702 | 7353 | 10

## OpenCode: what Eidnara added, by kind (tokens)

window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other
---|---|---|---|---|---|---|---|---|---|---|---|---|---
32000 | H | 1 | 10234 | 7551 | 73 | 2610 | 395 | 2194 | 0 | 9 | 3 | 0 | 9
32000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
16000 | all | 1 | 13513 | 7552 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
32000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
32000 | all | 10 | 18938 | 7551 | 4567 | 6820 | 2281 | 2193 | 1392 | 683 | 36 | 225 | 10
32000 | all | 50 | 20908 | 7551 | 4934 | 8423 | 2281 | 2193 | 1392 | 2295 | 36 | 225 | 1
32000 | all | 100 | 18425 | 7551 | 2892 | 7982 | 2281 | 2193 | 1392 | 2100 | 15 | 0 | 1
64000 | all | 1 | 13512 | 7550 | 73 | 5889 | 2281 | 2194 | 1392 | 9 | 3 | 0 | 10
64000 | all | 10 | 26110 | 7550 | 11554 | 7006 | 2281 | 2194 | 1392 | 9 | 96 | 1024 | 10
64000 | all | 50 | 36358 | 7550 | 17453 | 11355 | 2281 | 2194 | 1392 | 3166 | 237 | 2075 | 10
64000 | all | 100 | 34677 | 7550 | 15318 | 11809 | 2281 | 2194 | 1392 | 4616 | 144 | 1172 | 10
128000 | all | 1 | 13512 | 7552 | 73 | 5887 | 2281 | 2192 | 1392 | 9 | 3 | 0 | 10
128000 | all | 10 | 26104 | 7552 | 11554 | 6998 | 2281 | 2192 | 1392 | 9 | 96 | 1018 | 10
128000 | all | 50 | 40891 | 7552 | 21692 | 11647 | 2281 | 2192 | 1392 | 1053 | 426 | 4293 | 10
128000 | all | 100 | 69626 | 7552 | 44581 | 17493 | 2281 | 2192 | 1392 | 4190 | 690 | 6738 | 10
200000 | all | 1 | 13512 | 7551 | 73 | 5888 | 2281 | 2193 | 1392 | 9 | 3 | 0 | 10
200000 | all | 10 | 26104 | 7551 | 11554 | 6999 | 2281 | 2193 | 1392 | 9 | 96 | 1018 | 10
200000 | all | 50 | 37751 | 7551 | 18410 | 11790 | 2281 | 2193 | 1392 | 2337 | 288 | 3289 | 10
200000 | all | 100 | 104276 | 7551 | 78634 | 18091 | 2281 | 2193 | 1392 | 2337 | 930 | 8948 | 10

## Counts

- Pi, cells in which no turn was answered: 0 of 10 (none); the harness alone at those windows answered -.
- Pi, cells that began and ended before turn 100: 0 (none).
- Pi, cells that answered fewer turns than the harness alone at the same window: 1 of 10 (all@16k 98 against 100).
- Pi, cells in which earlier text of the person's left a request: 10 of 10; what the person was shown at that turn: mark 10.
- Pi, of those, by the product's fold: 9 (shown: mark 9).
- Pi, cells in which the person's text gave way before any part of Eidnara's: 10 of 10; cells in which a part of Eidnara's gave way first: 0 (none).
- Pi, cells in which Eidnara's tool list or guidance got smaller at any turn: 0 of 10.
- Pi, answered turns whose request went out without the memory block, in the 5 cells with the block on: all@16k 3 of 98 (1 notice); all@32k 0 of 100 (0 notice); all@64k 0 of 100 (0 notice); all@128k 0 of 100 (0 notice); all@200k 0 of 100 (0 notice).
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
