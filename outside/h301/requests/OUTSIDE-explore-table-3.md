OUTSIDE explore: the small window, part 3 of 4 (OpenCode: window by capability, and the day as a whole)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301, run `r1` on the default branch at `a611e993f`, OpenCode 1.19.6 (`opencode serve`, no terminal); part 1 (`OUTSIDE-explore-table-1`) says how the runs were made and what a column means. Both tables are printed by `bun outside/h301/rig/table.ts <runs>/r1` on the branch `eid-outside/eid-1/outside-h301-system`. Arms: `bare` the harness alone, `none` the product with none of the four, `T` tool access, `W` memory writes, `C` capture's block, `H` history editing, `all` the four. OpenCode alone sends 7,551 tokens of its own in every request (system text 2,378, eleven tools 5,173).

### OpenCode: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | - | - | - | -, -, - | 2, harness (1t, 1r) | notice | none | - | - | 2 | 1024 (0) | dead: 0 answered, last 0, loop@1
8000 | none | 1603 (20%) | - | - | - | -, -, - | none | - | none | - | - | 150 | - (0) | dead: 0 answered, last 0, loop@1
8000 | T | 2045 (26%) | - | - | - | -, -, - | none | - | none | - | - | 150 | - (0) | dead: 0 answered, last 0, loop@1
8000 | W | 3046 (38%) | - | - | - | -, -, - | none | - | none | - | - | 150 | - (0) | dead: 0 answered, last 0, loop@1
8000 | C | 2996 (37%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 150 | - (0) | dead: 0 answered, last 0, loop@1
8000 | H | 2609 (33%) | - | - | - | -, -, - | none | - | none | - | - | 5 | - (0) | dead: 0 answered, last 0
8000 | all | 5890 (74%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | - (0) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/27 | 0/29 | 0/28 | 0, 0, 0 | 4, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | none | 1601 (10%) | 13/20 | 13/20 | 15/15 | 1592, 1592, 1592 | 3, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | T | 2043 (13%) | 17/20 | 16/23 | 20/7 | 2034, 2034, 2034 | 3, harness (2t, 2r) | mark | none | - | - | 0 | 4096 (0) | 100
16000 | W | 3045 (19%) | 25/11 | 25/11 | 27/7 | 3036, 3036, 3036 | 2, harness (1t, 1r) | mark | none | - | - | 0 | 4096 (0) | 90 (10 lost)
16000 | C | 2995 (19%) | 25/11 | 25/11 | 26/7 | 2985, 2985, 2985 | 2, harness (1t, 1r) | mark | none | - | 0 (0) | 0 | 4096 (0) | 100
16000 | H | 2609 (16%) | 20/31 | - | - | 3043, -, - | 7, fold (2t, 2r) | error (prompt too long) | none | - | - | 12 | 4096 (0) | dead: 9 answered, last 16
16000 | all | 5887 (37%) | - | - | - | -, -, - | none | - | none | - | 0 (0) | 5 | 4096 (0) | dead: 2 answered, last 2
32000 | bare | 0 (0%) | 0/60 | 0/68 | 0/72 | 0, 0, 0 | 18, harness (12t, 12r) | mark | none | - | - | 0 | 4096 (0) | 100
32000 | none | 1602 (5%) | 8/56 | 9/45 | 9/46 | 1602, 1593, 1593 | 16, harness (11t, 11r) | notice (memory does not fit) | none | - | no block (1) | 0 | 4096 (0) | 100
32000 | T | 2045 (6%) | 13/53 | 13/51 | 14/50 | 2837, 2828, 2828 | 15, harness (11t, 11r) | notice (memory does not fit) | none | - | no block (1) | 0 | 4096 (0) | 100
32000 | W | 3047 (10%) | 15/52 | 13/57 | 12/59 | 3266, 3259, 3263 | 15, harness (10t, 10r) | notice (memory does not fit) | none | - | no block (1) | 0 | 4096 (0) | 100
32000 | C | 2997 (9%) | 14/52 | 13/53 | 13/54 | 2997, 2987, 2987 | 16, harness (11t, 11r) | mark | 15, block 29 to 0 | notice (memory does not fit) | 24 (1) | 0 | 4096 (0) | 100
32000 | H | 2608 (8%) | 24/36 | 28/34 | 31/26 | 4385, 5374, 5321 | 8, fold (3t, 2r) | nothing | 12, summary | nothing | - | 0 | 4096 (0) | 100
32000 | all | 5887 (18%) | 41/23 | 41/22 | 38/27 | 8453, 8647, 8320 | 5, fold (3t, 2r) | nothing | 12, summary | nothing | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/60 | 0/76 | 0/64 | 0, 0, 0 | 41, harness (30t, 30r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | none | 1604 (3%) | 8/56 | 5/74 | 6/68 | 1604, 1595, 1595 | 39, harness (28t, 28r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | T | 2046 (3%) | 13/53 | 9/72 | 10/71 | 2838, 3621, 3621 | 37, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | W | 3048 (5%) | 15/52 | 9/71 | 9/69 | 3269, 3473, 3260 | 38, harness (27t, 27r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | C | 2997 (5%) | 14/52 | 8/71 | 9/68 | 2997, 2987, 2987 | 39, harness (28t, 28r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
64000 | H | 2608 (4%) | 12/53 | 20/59 | 23/57 | 2692, 7314, 8313 | 28, fold (5t, 17r) | nothing | 84, summary | nothing | - | 0 | 8192 (0) | 100
64000 | all | 5888 (9%) | 27/44 | 44/24 | 38/38 | 7003, 10.7k, 12.1k | 18, fold (3t, 7r) | nothing | 86, summary | nothing | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | none | 1600 (1%) | 8/56 | 2/87 | 2/91 | 1600, 1600, 1600 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | T | 2043 (2%) | 13/53 | 8/81 | 7/85 | 2835, 6003, 6103 | 70, drop (0t, 11r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | W | 3044 (2%) | 15/52 | 5/84 | 4/87 | 3263, 3703, 3782 | 74, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | C | 2995 (2%) | 14/52 | 4/85 | 3/90 | 2995, 2995, 2995 | 76, drop (0t, 12r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | H | 2606 (2%) | 12/53 | 21/58 | 26/61 | 2690, 7494, 14.5k | 44, fold (10t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
128000 | all | 5887 (5%) | 27/44 | 35/48 | 53/26 | 7000, 15.6k, 19.1k | 43, fold (10t, 36r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/60 | 0/89 | 0/93 | 0, 0, 0 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | none | 1601 (1%) | 8/56 | 2/87 | 2/91 | 1601, 1601, 1601 | 76, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | T | 2045 (1%) | 13/53 | 8/81 | 7/85 | 2837, 6005, 6105 | 70, drop (0t, 11r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | W | 3046 (2%) | 15/52 | 5/84 | 4/87 | 3263, 3701, 3774 | 74, drop (0t, 12r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | C | 2997 (1%) | 14/52 | 4/85 | 3/90 | 2997, 2997, 2997 | 76, drop (0t, 12r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | H | 2608 (1%) | 12/53 | 35/46 | 15/77 | 2692, 13.7k, 15.1k | 49, fold (25t, 37r) | nothing | none | - | - | 0 | 8192 (0) | 100
200000 | all | 5887 (3%) | 27/44 | 43/40 | 26/68 | 6998, 19.7k, 29.8k | 45, fold (23t, 37r) | nothing | none | - | 0 (0) | 0 | 8192 (0) | 100

### OpenCode: the day as a whole (means over the requests on which a turn was answered; tokens)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
16000 | bare | 100 | 10638 | 7602 | 0 | 3036 | 0% | 29% | 2.2 | 2.2 | - | 0 | 49 | 291 | 12968 (81%)
16000 | none | 100 | 11554 | 7755 | 1592 | 2207 | 14% | 19% | 1 | 1 | - | 0 | 567 | 1335 | 13409 (84%)
16000 | T | 100 | 11471 | 7592 | 2113 | 1766 | 18% | 15% | 1.6 | 1.6 | - | 0 | 64 | 339 | 13610 (85%)
16000 | W | 90 | 12044 | 7589 | 3036 | 1418 | 25% | 12% | 1.2 | 1.2 | - | 0 | 74 | 349 | 12838 (80%)
16000 | C | 100 | 12046 | 7590 | 2985 | 1471 | 25% | 12% | 1.3 | 1.3 | 29 | 0 | 74 | 349 | 12790 (80%)
16000 | H | 9 | 14488 | 7552 | 3785 | 3150 | 26% | 22% | 3.1 | 2.7 | - | 8 | 0 | 36 | 17573 (110%)
16000 | all | 2 | 14819 | 7552 | 5895 | 1372 | 40% | 9% | 1.5 | 1.5 | 29 | 1 | 0 | 11 | 17481 (109%)
32000 | bare | 100 | 20683 | 7575 | 0 | 13108 | 0% | 63% | 11 | 11 | - | 0 | 7 | 213 | 28813 (90%)
32000 | none | 100 | 20837 | 7583 | 1594 | 11659 | 8% | 56% | 9.7 | 9.7 | - | 0 | 9 | 218 | 28652 (90%)
32000 | T | 100 | 20700 | 7584 | 2829 | 10287 | 14% | 50% | 8.6 | 8.6 | - | 0 | 9 | 224 | 28701 (90%)
32000 | W | 100 | 21733 | 7584 | 3170 | 10980 | 15% | 51% | 9.2 | 9.2 | - | 0 | 9 | 228 | 29604 (93%)
32000 | C | 100 | 21722 | 7582 | 2652 | 11488 | 12% | 53% | 9.5 | 9.5 | 22 | 0 | 9 | 218 | 28730 (90%)
32000 | H | 100 | 18003 | 7551 | 4989 | 5463 | 28% | 30% | 3.7 | 4.7 | - | 48 | 0 | 203 | 19575 (61%)
32000 | all | 100 | 20976 | 7559 | 8728 | 4688 | 42% | 22% | 3.4 | 3.9 | 29 | 50 | 0 | 222 | 24624 (77%)
64000 | bare | 100 | 35428 | 7567 | 0 | 27860 | 0% | 79% | 23.2 | 23.2 | - | 0 | 3 | 207 | 57612 (90%)
64000 | none | 100 | 35521 | 7574 | 1598 | 26349 | 4% | 74% | 21.9 | 21.9 | - | 0 | 3 | 207 | 56978 (89%)
64000 | T | 100 | 36133 | 7574 | 3672 | 24887 | 10% | 69% | 20.6 | 20.6 | - | 0 | 3 | 217 | 57164 (89%)
64000 | W | 100 | 36221 | 7574 | 3309 | 25338 | 9% | 70% | 21.1 | 21.2 | - | 0 | 3 | 217 | 56723 (89%)
64000 | C | 100 | 36298 | 7574 | 2991 | 25733 | 8% | 71% | 21.5 | 21.5 | 29 | 0 | 3 | 207 | 57381 (90%)
64000 | H | 100 | 30743 | 7550 | 6324 | 16869 | 21% | 55% | 23.2 | 12.3 | - | 26 | 0 | 210 | 43008 (67%)
64000 | all | 100 | 31519 | 7550 | 11295 | 12674 | 36% | 40% | 12.2 | 10.3 | 29 | 33 | 0 | 230 | 37789 (59%)
128000 | bare | 100 | 62006 | 7552 | 0 | 54454 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104356 (82%)
128000 | H | 100 | 45172 | 7552 | 6829 | 30791 | 15% | 68% | 39.2 | 23 | - | 6 | 0 | 210 | 77948 (61%)
128000 | all | 100 | 51299 | 7552 | 15812 | 27934 | 31% | 54% | 35.8 | 21.1 | 29 | 11 | 0 | 230 | 78493 (61%)
200000 | bare | 100 | 61910 | 7551 | 0 | 54359 | 0% | 88% | 50.5 | 44.3 | - | 0 | 0 | 201 | 104180 (52%)
200000 | H | 100 | 55022 | 7551 | 8943 | 38528 | 16% | 70% | 37.5 | 31.3 | - | 2 | 0 | 210 | 100593 (50%)
200000 | all | 100 | 62070 | 7551 | 17339 | 37180 | 28% | 60% | 37.6 | 29.8 | 29 | 3 | 0 | 230 | 115847 (58%)

Left out of the second table for length, and on the branch: the seven cells at 8,000, which answered no turn (305 model requests in five turns in the five arms without the fold, 6 in `H` and `all`), and at 128,000 and 200,000 the arms `none`, `T`, `W` and `C`, which keep the day as the harness alone does (50.5 typed messages whole, 41.7 to 44.3 file results) with 1,600 to 5,443 tokens of Eidnara's.

How to read the day: at 32,000 tokens with the four on, the mean request of 20,976 tokens is 36 percent the harness's, 42 percent Eidnara's and 22 percent the person's, and 3.4 of the person's typed messages stand whole, against 11 with the harness alone. At 16,000 the harness alone answers 100 turns with 2.2 typed messages whole; the product with none of the four on makes the harness compact 567 times against 49 (1,335 model requests a day against 291), and with history editing on the session ends: 9 answered turns with `H`, 2 with `all`.
