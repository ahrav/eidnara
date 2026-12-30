OUTSIDE explore: the small window, part 2 of 4 (Pi: window by capability, and the day as a whole)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301, run `r1` on the default branch at `a611e993f`, Pi 1.10.0; part 1 (`OUTSIDE-explore-table-1`) says how the runs were made and what a column means. Both tables are printed by `bun outside/h301/rig/table.ts <runs>/r1` on the branch `eid-outside/eid-1/outside-h301-system` from the records under `outside/h301/runs/r1`. Arms: `bare` the harness alone, `none` the product with none of the four, `T` tool access, `W` memory writes, `C` capture's block, `H` history editing, `all` the four. `2t, 2r` reads: two typed messages and two file results of earlier turns were gone.

### Pi: window by capability

window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 0 (0%) | 0/52 | 0/45 | - | 0, 0, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (75) | dead: 31 answered, last 77
8000 | none | 445 (6%) | 10/47 | - | - | 436, -, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (32) | dead: 9 answered, last 29
8000 | T | 894 (11%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (5) | dead: 1 answered, last 1
8000 | W | 1966 (25%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (5) | dead: 0 answered, last 0
8000 | C | 1839 (23%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 0 | 1 (5) | dead: 0 answered, last 0
8000 | H | 842 (11%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | - | 0 | 1 (5) | dead: 1 answered, last 1
8000 | all | 4201 (53%) | - | - | - | -, -, - | 3, harness (2t, 2r) | mark | none | - | 0 (0) | 2 | 1 (5) | dead: 0 answered, last 0
16000 | bare | 0 (0%) | 0/87 | 0/76 | 0/79 | 0, 0, 0 | 11, harness (7t, 7r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | none | 448 (3%) | 7/66 | 4/79 | 6/62 | 439, 439, 439 | 10, harness (6t, 6r) | mark | none | - | - | 0 | 1 (5) | 100
16000 | T | 894 (6%) | 11/66 | 11/63 | 11/57 | 885, 885, 885 | 9, harness (5t, 5r) | mark | none | - | - | 0 | 1 (4) | 100
16000 | W | 1967 (12%) | 25/56 | 24/54 | 22/51 | 2173, 2175, 1958 | 9, harness (5t, 5r) | mark | none | - | no block (1) | 0 | 1 (6) | 100
16000 | C | 1840 (12%) | 21/59 | 18/62 | 21/52 | 1830, 1830, 1830 | 9, harness (5t, 5r) | mark | 35, block 29 to 0 | notice (memory does not fit) | 0 (1) | 0 | 1 (7) | 100
16000 | H | 843 (5%) | 23/60 | 23/59 | 22/59 | 1870, 1896, 1652 | 8, fold (3t, 2r) | mark | 9, summary | mark | - | 0 | 1399 (0) | 100
16000 | all | 4203 (26%) | 51/36 | 49/37 | 58/25 | 5636, 5175, 4801 | 6, fold (3t, 2r) | mark | 7, summary | mark | 0 (1) | 0 | 1 (13) | 98 (2 lost)
32000 | bare | 0 (0%) | 0/87 | 0/86 | 0/82 | 0, 0, 0 | 27, harness (19t, 19r) | mark | none | - | - | 0 | 1 (1) | 100
32000 | none | 449 (1%) | 4/84 | 3/86 | 3/82 | 449, 440, 440 | 26, harness (18t, 18r) | notice (memory does not fit) | none | - | no block (1) | 0 | 2 (1) | 100
32000 | T | 896 (3%) | 13/76 | 11/80 | 10/81 | 1688, 2471, 2471 | 23, harness (15t, 15r) | mark | none | - | - | 0 | 95 (1) | 100
32000 | W | 1968 (6%) | 16/73 | 10/82 | 9/83 | 2181, 2176, 2176 | 24, harness (16t, 16r) | mark | none | - | no block (1) | 0 | 1 (2) | 100
32000 | C | 1841 (6%) | 14/75 | 9/82 | 9/80 | 1841, 1831, 1831 | 25, harness (17t, 17r) | mark | 41, block 29 to 0 | notice (memory does not fit) | 2 (1) | 0 | 1 (1) | 100
32000 | H | 842 (3%) | 8/80 | 20/72 | 21/71 | 926, 3697, 3765 | 19, fold (3t, 7r) | mark | 32, summary | mark | - | 0 | 4096 (0) | 100
32000 | all | 4205 (13%) | 32/59 | 56/35 | 50/40 | 5318, 8889, 7748 | 12, fold (3t, 2r) | mark | 22, summary | mark | 0 (0) | 0 | 4096 (0) | 100
64000 | bare | 0 (0%) | 0/87 | 0/93 | 0/92 | 0, 0, 0 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | none | 448 (1%) | 4/84 | 2/91 | 2/90 | 448, 439, 439 | 46, harness (26t, 26r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | T | 895 (1%) | 13/76 | 10/84 | 9/85 | 1687, 3262, 3262 | 43, harness (23t, 23r) | figure | none | - | - | 0 | 8192 (0) | 100
64000 | W | 1967 (3%) | 16/73 | 8/86 | 6/87 | 2190, 2396, 2171 | 43, harness (24t, 24r) | mark | none | - | - | 0 | 8192 (0) | 100
64000 | C | 1840 (3%) | 14/75 | 6/88 | 6/88 | 1840, 1830, 1830 | 44, harness (24t, 24r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
64000 | H | 841 (1%) | 8/80 | 4/94 | 18/78 | 925, 1939, 6640 | 55, fold (50t, 50r) | mark | none | - | - | 0 | 80 (1) | 100
64000 | all | 4203 (7%) | 32/59 | 33/63 | 47/48 | 5312, 11.6k, 15.1k | 38, harness (19t, 19r) | mark | 93, summary | mark | 0 (0) | 0 | 8192 (0) | 100
128000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | none | 449 (0%) | 4/84 | 1/96 | 0/98 | 449, 449, 449 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | T | 896 (1%) | 13/76 | 9/89 | 11/80 | 1688, 4856, 2471 | 100, harness (82t, 82r) | mark | none | - | - | 0 | 8192 (0) | 100
128000 | W | 1968 (2%) | 16/73 | 5/92 | 3/96 | 2189, 2633, 3069 | none | - | none | - | - | 0 | 8192 (0) | 100
128000 | C | 1841 (1%) | 14/75 | 3/94 | 2/97 | 1841, 1841, 1841 | none | - | none | - | 0 (0) | 0 | 8192 (0) | 100
128000 | H | 842 (1%) | 8/80 | 4/94 | 13/85 | 926, 1940, 9130 | 56, fold (20t, 47r) | mark | none | - | - | 0 | 8192 (0) | 100
128000 | all | 4204 (3%) | 32/59 | 16/81 | 45/52 | 5313, 10.1k, 25.7k | 52, fold (15t, 37r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | bare | 0 (0%) | 0/87 | 0/97 | 0/99 | 0, 0, 0 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | none | 450 (0%) | 4/84 | 1/96 | 0/98 | 450, 450, 450 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | T | 897 (0%) | 13/76 | 9/89 | 8/91 | 1689, 4857, 8817 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | W | 1968 (1%) | 16/73 | 5/92 | 3/96 | 2189, 2625, 3069 | none | - | none | - | - | 0 | 8192 (0) | 100
200000 | C | 1842 (1%) | 14/75 | 3/94 | 2/97 | 1842, 1842, 1842 | none | - | none | - | 0 (0) | 0 | 8192 (0) | 100
200000 | H | 844 (0%) | 8/80 | 4/94 | 26/71 | 928, 1942, 14.5k | 74, fold (38t, 67r) | mark | none | - | - | 0 | 8192 (0) | 100
200000 | all | 4204 (2%) | 32/59 | 16/81 | 35/63 | 5315, 10.1k, 26.9k | 69, fold (33t, 57r) | mark | none | - | 0 (0) | 0 | 8192 (0) | 100

### Pi: the day as a whole (means over the requests on which a turn was answered; tokens)

window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | largest request (% of window)
---|---|---|---|---|---|---|---|---|---|---|---|---|---|---
8000 | bare | 31 | 3057 | 1976 | 0 | 1081 | 0% | 35% | 1.7 | 1.7 | - | 0 | 70 | 6559 (82%)
8000 | none | 9 | 3225 | 1789 | 438 | 997 | 14% | 31% | 1.9 | 1.9 | - | 0 | 34 | 6155 (77%)
8000 | T | 1 | 2974 | 1455 | 894 | 625 | 30% | 21% | 1 | 1 | - | 0 | 8 | 5877 (73%)
8000 | H | 1 | 2925 | 1455 | 845 | 625 | 29% | 21% | 1 | 1 | - | 0 | 6 | 5613 (70%)
16000 | bare | 100 | 8356 | 1979 | 0 | 6377 | 0% | 76% | 6.5 | 6.5 | - | 0 | 15 | 11869 (74%)
16000 | none | 100 | 8612 | 1978 | 440 | 6194 | 5% | 72% | 6.2 | 6.2 | - | 0 | 17 | 11825 (74%)
16000 | T | 100 | 8927 | 2005 | 1290 | 5632 | 14% | 63% | 5.6 | 5.6 | - | 0 | 20 | 11868 (74%)
16000 | W | 100 | 9423 | 1983 | 2014 | 5426 | 21% | 58% | 5.4 | 5.4 | - | 0 | 24 | 11854 (74%)
16000 | C | 100 | 8950 | 1986 | 1831 | 5132 | 20% | 57% | 5.5 | 5.5 | 29 | 0 | 23 | 11845 (74%)
16000 | H | 100 | 8236 | 1454 | 1684 | 5098 | 20% | 62% | 4.8 | 5.2 | - | 38 | 0 | 10177 (64%)
16000 | all | 98 | 9570 | 1473 | 5428 | 2669 | 57% | 28% | 2.2 | 2.7 | 29 | 73 | 18 | 11711 (73%)
32000 | bare | 100 | 17444 | 1878 | 0 | 15566 | 0% | 89% | 15.4 | 15.4 | - | 0 | 5 | 27886 (87%)
32000 | none | 100 | 17572 | 1876 | 442 | 15253 | 3% | 87% | 15 | 15 | - | 0 | 5 | 27767 (87%)
32000 | T | 100 | 17898 | 1880 | 2014 | 14005 | 11% | 78% | 14 | 14 | - | 0 | 5 | 27755 (87%)
32000 | W | 100 | 18307 | 1886 | 2120 | 14301 | 12% | 78% | 14.3 | 14.3 | - | 0 | 5 | 27781 (87%)
32000 | C | 100 | 18685 | 1882 | 1805 | 14998 | 10% | 80% | 14.7 | 14.7 | 28.4 | 0 | 5 | 27656 (86%)
32000 | H | 100 | 15404 | 1453 | 3028 | 10923 | 20% | 71% | 12 | 10.6 | - | 37 | 0 | 20573 (64%)
32000 | all | 100 | 15953 | 1453 | 7585 | 6915 | 48% | 43% | 6.8 | 6.9 | 29 | 39 | 0 | 19971 (62%)
64000 | bare | 100 | 29550 | 1749 | 0 | 27801 | 0% | 94% | 27.4 | 27.4 | - | 0 | 3 | 47395 (74%)
64000 | none | 100 | 29985 | 1741 | 443 | 27801 | 1% | 93% | 27.4 | 27.4 | - | 0 | 3 | 47615 (74%)
64000 | T | 100 | 30709 | 1761 | 2933 | 26016 | 10% | 85% | 25.7 | 25.7 | - | 0 | 3 | 47603 (74%)
64000 | W | 100 | 30551 | 1750 | 2264 | 26537 | 7% | 87% | 26.4 | 26.4 | - | 0 | 3 | 47499 (74%)
64000 | C | 100 | 30399 | 1752 | 1834 | 26813 | 6% | 88% | 26.6 | 26.6 | 29 | 0 | 3 | 47401 (74%)
64000 | H | 100 | 29247 | 1454 | 3806 | 23987 | 13% | 82% | 27.1 | 22.9 | - | 3 | 1 | 59624 (93%)
64000 | all | 100 | 29375 | 1457 | 10859 | 17059 | 37% | 58% | 22.9 | 15.5 | 29 | 11 | 1 | 47286 (74%)
128000 | bare | 100 | 52592 | 1466 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 103154 (81%)
128000 | T | 100 | 56630 | 1461 | 4872 | 50297 | 9% | 89% | 49.7 | 49.7 | - | 0 | 1 | 111679 (87%)
128000 | H | 100 | 38093 | 1453 | 4624 | 32016 | 12% | 84% | 41.5 | 29.4 | - | 3 | 0 | 69821 (55%)
128000 | all | 100 | 44018 | 1453 | 12993 | 29572 | 30% | 67% | 38.3 | 26.8 | 29 | 4 | 0 | 79073 (62%)
200000 | bare | 100 | 52591 | 1465 | 0 | 51126 | 0% | 97% | 50.5 | 50.5 | - | 0 | 0 | 103153 (52%)
200000 | T | 100 | 57514 | 1452 | 4936 | 51126 | 9% | 89% | 50.5 | 50.5 | - | 0 | 0 | 111957 (56%)
200000 | H | 100 | 40789 | 1452 | 5095 | 34242 | 12% | 84% | 40.2 | 32.4 | - | 1 | 0 | 78041 (39%)
200000 | all | 100 | 48943 | 1452 | 13185 | 34305 | 27% | 70% | 39.9 | 32.3 | 29 | 2 | 0 | 82890 (41%)

Left out of the second table for length, and on the branch: the three cells at 8,000 that answered no turn (`W`, `C`, `all`), and at 128,000 and 200,000 the arms `none`, `W` and `C`, which keep the whole day as the harness alone does (person 51,126, 50.5 typed messages whole) with 449 to 2,560 tokens of Eidnara's.

How to read the day: at 16,000 tokens the harness alone holds 6.5 of the person's typed messages word for word in the mean request; each single capability takes that to 4.8 to 5.6, and the four together to 2.2, with Eidnara's parts at 57 percent of the mean request and the person's at 28. At 200,000 the harness alone keeps the whole day (largest request 103,153 tokens, 52 percent of the window); with history editing on, the fold takes 33 typed messages and 57 file results out at turn 69, at a request of 82,890 tokens, 41 percent of the window.
