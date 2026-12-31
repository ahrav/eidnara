## 1. The model held against the build's own answers

| run | Finds of `memory` alone | equal to the model | Finds of `host_records` alone | equal to the model |
| --- | --- | --- | --- | --- |
| tip-a | 1564 | 1564 | 1564 | 1564 |
| tip-b | 1564 | 1564 | 1564 | 1564 |
| proto-tip | 1564 | 1564 | 1564 | 1564 |

## 2. What each source got of the cut, by run and limit (both orders of `sources`, all questions)

`both hold` counts the Finds in which each source holds a record with at least as many of the question's terms as the answer's last result. `one source alone` counts those of them whose answer holds results of one source only.

| run | rule | limit | Finds | equal to the rule's list and sound | both reports `complete`, `current` | both hold | one source alone | no live record | no memory | the live source's first record of its most terms is a result | its median place |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | tip | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 2188 (100.0%) | 0 (0.0%) | 486 of 3128 (15.5%) | 1 |
| tip-a | tip | 2 | 3128 | 3128 | 3128 | 2678 | 1736 (64.8%) | 1736 (64.8%) | 0 (0.0%) | 828 of 3128 (26.5%) | 1 |
| tip-a | tip | 5 | 3128 | 3128 | 3128 | 2968 | 1094 (36.9%) | 1094 (36.9%) | 0 (0.0%) | 1620 of 3128 (51.8%) | 2 |
| tip-a | tip | 10 | 3128 | 3128 | 3128 | 3062 | 678 (22.1%) | 678 (22.1%) | 0 (0.0%) | 2100 of 3128 (67.1%) | 3 |
| tip-a | tip | 32 | 3128 | 3128 | 3128 | 3102 | 124 (4.0%) | 124 (4.0%) | 0 (0.0%) | 2774 of 3128 (88.7%) | 4 |
| tip-b | tip | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 2188 (100.0%) | 0 (0.0%) | 486 of 3128 (15.5%) | 1 |
| tip-b | tip | 2 | 3128 | 3128 | 3128 | 2678 | 1736 (64.8%) | 1736 (64.8%) | 0 (0.0%) | 828 of 3128 (26.5%) | 1 |
| tip-b | tip | 5 | 3128 | 3128 | 3128 | 2968 | 1094 (36.9%) | 1094 (36.9%) | 0 (0.0%) | 1620 of 3128 (51.8%) | 2 |
| tip-b | tip | 10 | 3128 | 3128 | 3128 | 3062 | 678 (22.1%) | 678 (22.1%) | 0 (0.0%) | 2100 of 3128 (67.1%) | 3 |
| tip-b | tip | 32 | 3128 | 3128 | 3128 | 3102 | 124 (4.0%) | 124 (4.0%) | 0 (0.0%) | 2774 of 3128 (88.7%) | 4 |
| proto-tip | tip | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 2188 (100.0%) | 0 (0.0%) | 486 of 3128 (15.5%) | 1 |
| proto-tip | tip | 2 | 3128 | 3128 | 3128 | 2678 | 1736 (64.8%) | 1736 (64.8%) | 0 (0.0%) | 828 of 3128 (26.5%) | 1 |
| proto-tip | tip | 5 | 3128 | 3128 | 3128 | 2968 | 1094 (36.9%) | 1094 (36.9%) | 0 (0.0%) | 1620 of 3128 (51.8%) | 2 |
| proto-tip | tip | 10 | 3128 | 3128 | 3128 | 3062 | 678 (22.1%) | 678 (22.1%) | 0 (0.0%) | 2100 of 3128 (67.1%) | 3 |
| proto-tip | tip | 32 | 3128 | 3128 | 3128 | 3102 | 124 (4.0%) | 124 (4.0%) | 0 (0.0%) | 2774 of 3128 (88.7%) | 4 |
| proto-sources | sources | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 1094 (50.0%) | 1094 (50.0%) | 1632 of 3128 (52.2%) | 1 |
| proto-sources | sources | 2 | 3128 | 3128 | 3128 | 2678 | 1834 (68.5%) | 868 (32.4%) | 966 (36.1%) | 1970 of 3128 (63.0%) | 1 |
| proto-sources | sources | 5 | 3128 | 3128 | 3128 | 2968 | 1145 (38.6%) | 547 (18.4%) | 598 (20.1%) | 2481 of 3128 (79.3%) | 1 |
| proto-sources | sources | 10 | 3128 | 3128 | 3128 | 3062 | 710 (23.2%) | 339 (11.1%) | 371 (12.1%) | 2757 of 3128 (88.1%) | 1 |
| proto-sources | sources | 32 | 3128 | 3128 | 3128 | 3102 | 207 (6.7%) | 62 (2.0%) | 145 (4.7%) | 3066 of 3128 (98.0%) | 1 |
| proto-rr-a | round-robin | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 1094 (50.0%) | 1094 (50.0%) | 1632 of 3128 (52.2%) | 1 |
| proto-rr-a | round-robin | 2 | 3128 | 3128 | 3128 | 2678 | 185 (6.9%) | 52 (1.9%) | 133 (5.0%) | 2786 of 3128 (89.1%) | 1 |
| proto-rr-a | round-robin | 5 | 3128 | 3128 | 3128 | 2968 | 18 (0.6%) | 14 (0.5%) | 4 (0.1%) | 3014 of 3128 (96.4%) | 1 |
| proto-rr-a | round-robin | 10 | 3128 | 3128 | 3128 | 3062 | 6 (0.2%) | 6 (0.2%) | 0 (0.0%) | 3090 of 3128 (98.8%) | 1 |
| proto-rr-a | round-robin | 32 | 3128 | 3128 | 3128 | 3102 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3128 of 3128 (100.0%) | 1 |
| proto-rr-b | round-robin | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 1094 (50.0%) | 1094 (50.0%) | 1632 of 3128 (52.2%) | 1 |
| proto-rr-b | round-robin | 2 | 3128 | 3128 | 3128 | 2678 | 185 (6.9%) | 52 (1.9%) | 133 (5.0%) | 2786 of 3128 (89.1%) | 1 |
| proto-rr-b | round-robin | 5 | 3128 | 3128 | 3128 | 2968 | 18 (0.6%) | 14 (0.5%) | 4 (0.1%) | 3014 of 3128 (96.4%) | 1 |
| proto-rr-b | round-robin | 10 | 3128 | 3128 | 3128 | 3062 | 6 (0.2%) | 6 (0.2%) | 0 (0.0%) | 3090 of 3128 (98.8%) | 1 |
| proto-rr-b | round-robin | 32 | 3128 | 3128 | 3128 | 3102 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3128 of 3128 (100.0%) | 1 |
| proto-ls-a | least-served | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 1094 (50.0%) | 1094 (50.0%) | 1632 of 3128 (52.2%) | 1 |
| proto-ls-a | least-served | 2 | 3128 | 3128 | 3128 | 2678 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2838 of 3128 (90.7%) | 1 |
| proto-ls-a | least-served | 5 | 3128 | 3128 | 3128 | 2968 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3028 of 3128 (96.8%) | 1 |
| proto-ls-a | least-served | 10 | 3128 | 3128 | 3128 | 3062 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3096 of 3128 (99.0%) | 1 |
| proto-ls-a | least-served | 32 | 3128 | 3128 | 3128 | 3102 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3128 of 3128 (100.0%) | 1 |
| proto-ls-b | least-served | 1 | 3128 | 3128 | 3128 | 2188 | 2188 (100.0%) | 1094 (50.0%) | 1094 (50.0%) | 1632 of 3128 (52.2%) | 1 |
| proto-ls-b | least-served | 2 | 3128 | 3128 | 3128 | 2678 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2838 of 3128 (90.7%) | 1 |
| proto-ls-b | least-served | 5 | 3128 | 3128 | 3128 | 2968 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3028 of 3128 (96.8%) | 1 |
| proto-ls-b | least-served | 10 | 3128 | 3128 | 3128 | 3062 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3096 of 3128 (99.0%) | 1 |
| proto-ls-b | least-served | 32 | 3128 | 3128 | 3128 | 3102 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 3128 of 3128 (100.0%) | 1 |

Answers that are not their rule's list or break the audit: 0.

## 3. The same by the words of the question (limits 5 and 10) and by the order of `sources`

| run | limit | words | Finds | both hold | one source alone | no live record | no memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | 5 | 1 | 1828 | 1828 | 726 (39.7%) | 726 | 0 |
| tip-a | 5 | 2 | 426 | 380 | 154 (40.5%) | 154 | 0 |
| tip-a | 5 | 3 | 442 | 396 | 118 (29.8%) | 118 | 0 |
| tip-a | 5 | 4 | 432 | 364 | 96 (26.4%) | 96 | 0 |
| tip-a | 10 | 1 | 1828 | 1828 | 372 (20.4%) | 372 | 0 |
| tip-a | 10 | 2 | 426 | 400 | 112 (28.0%) | 112 | 0 |
| tip-a | 10 | 3 | 442 | 428 | 94 (22.0%) | 94 | 0 |
| tip-a | 10 | 4 | 432 | 406 | 100 (24.6%) | 100 | 0 |
| proto-sources | 5 | 1 | 1828 | 1828 | 822 (45.0%) | 363 | 459 |
| proto-sources | 5 | 2 | 426 | 380 | 146 (38.4%) | 77 | 69 |
| proto-sources | 5 | 3 | 442 | 396 | 98 (24.7%) | 59 | 39 |
| proto-sources | 5 | 4 | 432 | 364 | 79 (21.7%) | 48 | 31 |
| proto-sources | 10 | 1 | 1828 | 1828 | 445 (24.3%) | 186 | 259 |
| proto-sources | 10 | 2 | 426 | 400 | 110 (27.5%) | 56 | 54 |
| proto-sources | 10 | 3 | 442 | 428 | 81 (18.9%) | 47 | 34 |
| proto-sources | 10 | 4 | 432 | 406 | 74 (18.2%) | 50 | 24 |
| proto-rr-a | 5 | 1 | 1828 | 1828 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 5 | 2 | 426 | 380 | 2 (0.5%) | 2 | 0 |
| proto-rr-a | 5 | 3 | 442 | 396 | 6 (1.5%) | 4 | 2 |
| proto-rr-a | 5 | 4 | 432 | 364 | 10 (2.7%) | 8 | 2 |
| proto-rr-a | 10 | 1 | 1828 | 1828 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 10 | 2 | 426 | 400 | 1 (0.3%) | 1 | 0 |
| proto-rr-a | 10 | 3 | 442 | 428 | 1 (0.2%) | 1 | 0 |
| proto-rr-a | 10 | 4 | 432 | 406 | 4 (1.0%) | 4 | 0 |
| proto-ls-a | 5 | 1 | 1828 | 1828 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 2 | 426 | 380 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 3 | 442 | 396 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 4 | 432 | 364 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 1 | 1828 | 1828 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 2 | 426 | 400 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 3 | 442 | 428 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 4 | 432 | 406 | 0 (0.0%) | 0 | 0 |

| run | limit | `sources` | Finds | both hold | one source alone | no live record | no memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | 2 | memory, host_records | 1564 | 1339 | 868 (64.8%) | 868 | 0 |
| tip-a | 2 | host_records, memory | 1564 | 1339 | 868 (64.8%) | 868 | 0 |
| tip-a | 5 | memory, host_records | 1564 | 1484 | 547 (36.9%) | 547 | 0 |
| tip-a | 5 | host_records, memory | 1564 | 1484 | 547 (36.9%) | 547 | 0 |
| tip-a | 10 | memory, host_records | 1564 | 1531 | 339 (22.1%) | 339 | 0 |
| tip-a | 10 | host_records, memory | 1564 | 1531 | 339 (22.1%) | 339 | 0 |
| tip-a | 32 | memory, host_records | 1564 | 1551 | 62 (4.0%) | 62 | 0 |
| tip-a | 32 | host_records, memory | 1564 | 1551 | 62 (4.0%) | 62 | 0 |
| proto-sources | 2 | memory, host_records | 1564 | 1339 | 868 (64.8%) | 868 | 0 |
| proto-sources | 2 | host_records, memory | 1564 | 1339 | 966 (72.1%) | 0 | 966 |
| proto-sources | 5 | memory, host_records | 1564 | 1484 | 547 (36.9%) | 547 | 0 |
| proto-sources | 5 | host_records, memory | 1564 | 1484 | 598 (40.3%) | 0 | 598 |
| proto-sources | 10 | memory, host_records | 1564 | 1531 | 339 (22.1%) | 339 | 0 |
| proto-sources | 10 | host_records, memory | 1564 | 1531 | 371 (24.2%) | 0 | 371 |
| proto-sources | 32 | memory, host_records | 1564 | 1551 | 62 (4.0%) | 62 | 0 |
| proto-sources | 32 | host_records, memory | 1564 | 1551 | 145 (9.3%) | 0 | 145 |
| proto-rr-a | 2 | memory, host_records | 1564 | 1339 | 52 (3.9%) | 52 | 0 |
| proto-rr-a | 2 | host_records, memory | 1564 | 1339 | 133 (9.9%) | 0 | 133 |
| proto-rr-a | 5 | memory, host_records | 1564 | 1484 | 14 (0.9%) | 14 | 0 |
| proto-rr-a | 5 | host_records, memory | 1564 | 1484 | 4 (0.3%) | 0 | 4 |
| proto-rr-a | 10 | memory, host_records | 1564 | 1531 | 6 (0.4%) | 6 | 0 |
| proto-rr-a | 10 | host_records, memory | 1564 | 1531 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 32 | memory, host_records | 1564 | 1551 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 32 | host_records, memory | 1564 | 1551 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 2 | memory, host_records | 1564 | 1339 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 2 | host_records, memory | 1564 | 1339 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | memory, host_records | 1564 | 1484 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | host_records, memory | 1564 | 1484 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | memory, host_records | 1564 | 1531 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | host_records, memory | 1564 | 1531 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 32 | memory, host_records | 1564 | 1551 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 32 | host_records, memory | 1564 | 1551 | 0 (0.0%) | 0 | 0 |

## 4. Runs against each other

- tip-a against tip-b (the tip's build twice): 0 of 15640 answers differ in their results.
- proto-tip against tip-a (the prototype's build with no variable against the tip's build): 0 differ.
- proto-rr-a against proto-rr-b (round-robin twice): 0 differ.
- proto-ls-a against proto-ls-b (least-served twice): 0 differ.
- proto-sources against tip-a: 9712 differ; proto-rr-a against tip-a: 12335 differ; proto-ls-a against tip-a: 12239 differ; proto-ls-a against proto-rr-a: 3012 differ.
- tip-a: the order of `sources` changes the results of 0 of 7820 pairs of Finds.
- proto-sources: the order of `sources` changes the results of 6921 of 7820 pairs of Finds.
- proto-rr-a: the order of `sources` changes the results of 6921 of 7820 pairs of Finds.
- proto-ls-a: the order of `sources` changes the results of 6418 of 7820 pairs of Finds.

## 5. The ties the cut meets

| words | questions | memories that hold the most terms held by any memory (median, 90th, most) | live records sent that hold the most terms held by any (median, 90th, most) | questions in which both sources' best records hold equally many terms |
| --- | --- | --- | --- | --- |
| 1 | 914 | 3, 19, 64 | 5, 27, 100 | 914 (100.0%) |
| 2 | 213 | 4, 22, 58 | 2, 34, 100 | 108 (50.7%) |
| 3 | 221 | 2, 10, 54 | 1, 6, 100 | 50 (22.6%) |
| 4 | 216 | 2, 7, 58 | 1, 7, 100 | 22 (10.2%) |

## 6. The time of a spanning Find, from the gateway's log (`duration_us`)

| run | Finds | median | 95th | 99th | mean |
| --- | --- | --- | --- | --- | --- |
| tip-a | 15640 | 970 us | 2135 us | 2357 us | 1074 us |
| tip-b | 15640 | 997 us | 2175 us | 2397 us | 1100 us |
| proto-tip | 15640 | 982 us | 2093 us | 2321 us | 1077 us |
| proto-sources | 15640 | 885 us | 1732 us | 2354 us | 979 us |
| proto-rr-a | 15640 | 967 us | 1855 us | 2224 us | 1047 us |
| proto-rr-b | 15640 | 922 us | 1801 us | 2188 us | 1008 us |
| proto-ls-a | 15640 | 966 us | 1832 us | 2174 us | 1047 us |
| proto-ls-b | 15640 | 987 us | 1862 us | 2190 us | 1064 us |

The same by the count of memories among the results, limit 32 alone (a memory in the cut has its key looked up at the daemon; a live record costs no call):

| run | memories among the results | Finds | median |
| --- | --- | --- | --- |
| tip-a | 0 | 26 | 333 us |
| tip-a | 1 to 4 | 1182 | 820 us |
| tip-a | 5 to 16 | 726 | 1160 us |
| tip-a | 17 to 32 | 1194 | 2207 us |
| tip-b | 0 | 26 | 336 us |
| tip-b | 1 to 4 | 1182 | 838 us |
| tip-b | 5 to 16 | 726 | 1186 us |
| tip-b | 17 to 32 | 1194 | 2246 us |
| proto-ls-a | 0 | 26 | 350 us |
| proto-ls-a | 1 to 4 | 1182 | 854 us |
| proto-ls-a | 5 to 16 | 1648 | 1668 us |
| proto-ls-a | 17 to 32 | 272 | 2191 us |

Three rounds on one daemon (the prototype's build), each round the tip's gateway, then the prototype's gateway with no variable, then with `least-served`:

| round | the tip's gateway, median (95th) | the prototype's, no variable | the prototype's, least-served |
| --- | --- | --- | --- |
| 1 | 954 us (2050 us) | 1007 us (2200 us) | 961 us (1781 us) |
| 2 | 957 us (2097 us) | 991 us (2156 us) | 938 us (1797 us) |
| 3 | 1007 us (2171 us) | 1031 us (2233 us) | 954 us (1803 us) |

A binding of version 1 alone: the tip's gateway and the prototype's gateway under `least-served` give the same results in the same order in 15640 of 15640 Finds; 0 answers carry a `provenance`.

## 7. A host's own merge of two Finds of one source each, by rank alone (run tip-a, each source at limit 32)

`out of order` counts the questions whose merged list, cut at the limit, holds a record with fewer of the question's terms ahead of one with more. `loses` counts those whose cut leaves out a record with more terms than one it keeps. The counts of terms are the model's, which no answer carries.

| the host's merge | limit | questions of two to four words with records of both sources | out of order | loses a record with more terms |
| --- | --- | --- | --- | --- |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 5 | 637 | 474 (74.4%) | 202 (31.7%) |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 10 | 637 | 527 (82.7%) | 214 (33.6%) |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 32 | 637 | 566 (88.9%) | 114 (17.9%) |
| one of each in turn, live first | 5 | 637 | 387 (60.8%) | 276 (43.3%) |
| one of each in turn, live first | 10 | 637 | 470 (73.8%) | 214 (33.6%) |
| one of each in turn, live first | 32 | 637 | 509 (79.9%) | 114 (17.9%) |
| all memories, then the live records | 5 | 637 | 37 (5.8%) | 370 (58.1%) |
| all memories, then the live records | 10 | 637 | 76 (11.9%) | 394 (61.9%) |
| all memories, then the live records | 32 | 637 | 224 (35.2%) | 355 (55.7%) |
| by the count of terms, then in turn (needs the count) | 5 | 637 | 0 (0.0%) | 0 (0.0%) |
| by the count of terms, then in turn (needs the count) | 10 | 637 | 0 (0.0%) | 0 (0.0%) |
| by the count of terms, then in turn (needs the count) | 32 | 637 | 0 (0.0%) | 0 (0.0%) |

## 8. The same live records sent in the opposite order

- The tip's gateway, version 2 (rev-tipgw against tip-a): the same results in the same order in 15640 of 15640 Finds.
- The tip's gateway, version 1 (rev-v1-tipgw against v1-tipgw): 15640 of 15640.
- The prototype under least-served (rev-proto-ls against proto-ls-a): 4976 of 15640.
- The tip's gateway, version 1 (v1-tipgw): the order of `sources` changes the results of 0 of 7820 pairs of Finds.

## 9. The host's page and the report's words (run tip-a)

- Questions for which the tracker holds more records with a word of the question than the page of 100 that the host sends: 253 of 1564 (the most held: 375 of 1124).
- Spanning Finds whose report of `host_records` reads `complete`, `current`: 15640 of 15640.
- The reports of all spanning Finds, by source, outcome and freshness: memory complete current: 15640; host_records complete current: 15640.

## 10. The places each source gets, and each source's own first record

Over the Finds in which both sources hold a record with a term of the question. `first` is the source's first record of its most terms, in its own order.

| run | limit | Finds | memories a Find, mean | live records a Find, mean | the memory's first is a result | the live source's first is a result |
| --- | --- | --- | --- | --- | --- | --- |
| tip-a | 1 | 3102 | 0.83 | 0.17 | 2590 (83.5%) | 462 (14.9%) |
| tip-a | 2 | 3102 | 1.61 | 0.39 | 2968 (95.7%) | 804 (25.9%) |
| tip-a | 5 | 3102 | 3.48 | 1.19 | 3068 (98.9%) | 1596 (51.5%) |
| tip-a | 10 | 3102 | 5.90 | 2.39 | 3094 (99.7%) | 2074 (66.9%) |
| tip-a | 32 | 3102 | 13.32 | 6.74 | 3102 (100.0%) | 2748 (88.6%) |
| proto-sources | 1 | 3102 | 0.48 | 0.52 | 1496 (48.2%) | 1606 (51.8%) |
| proto-sources | 2 | 3102 | 1.02 | 0.98 | 2002 (64.5%) | 1944 (62.7%) |
| proto-sources | 5 | 3102 | 2.41 | 2.26 | 2470 (79.6%) | 2455 (79.1%) |
| proto-sources | 10 | 3102 | 4.24 | 4.05 | 2723 (87.8%) | 2731 (88.0%) |
| proto-sources | 32 | 3102 | 9.52 | 10.54 | 2957 (95.3%) | 3040 (98.0%) |
| proto-rr-a | 1 | 3102 | 0.48 | 0.52 | 1496 (48.2%) | 1606 (51.8%) |
| proto-rr-a | 2 | 3102 | 1.02 | 0.98 | 2835 (91.4%) | 2760 (89.0%) |
| proto-rr-a | 5 | 3102 | 2.43 | 2.24 | 3064 (98.8%) | 2988 (96.3%) |
| proto-rr-a | 10 | 3102 | 4.27 | 4.01 | 3094 (99.7%) | 3064 (98.8%) |
| proto-rr-a | 32 | 3102 | 10.00 | 10.06 | 3102 (100.0%) | 3102 (100.0%) |
| proto-ls-a | 1 | 3102 | 0.48 | 0.52 | 1496 (48.2%) | 1606 (51.8%) |
| proto-ls-a | 2 | 3102 | 1.05 | 0.95 | 2968 (95.7%) | 2812 (90.7%) |
| proto-ls-a | 5 | 3102 | 2.41 | 2.26 | 3068 (98.9%) | 3002 (96.8%) |
| proto-ls-a | 10 | 3102 | 4.20 | 4.09 | 3094 (99.7%) | 3070 (99.0%) |
| proto-ls-a | 32 | 3102 | 9.58 | 10.48 | 3102 (100.0%) | 3102 (100.0%) |
