## 1. The model held against the build's own answers

| run | Finds of `memory` alone | equal to the model | Finds of `host_records` alone | equal to the model |
| --- | --- | --- | --- | --- |
| tip-a | 1020 | 1020 | 1020 | 1020 |
| tip-b | 1020 | 1020 | 1020 | 1020 |
| proto-tip | 1020 | 1020 | 1020 | 1020 |

## 2. What each source got of the cut, by run and limit (both orders of `sources`, all questions)

`both hold` counts the Finds in which each source holds a record with at least as many of the question's terms as the answer's last result. `one source alone` counts those of them whose answer holds results of one source only.

| run | rule | limit | Finds | equal to the rule's list and sound | both reports `complete`, `current` | both hold | one source alone | no live record | no memory | the live source's first record of its most terms is a result | its median place |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | tip | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 1276 (100.0%) | 0 (0.0%) | 306 of 2012 (15.2%) | 1 |
| tip-a | tip | 2 | 2040 | 2040 | 2040 | 1712 | 1142 (66.7%) | 1142 (66.7%) | 0 (0.0%) | 508 of 2012 (25.2%) | 1 |
| tip-a | tip | 5 | 2040 | 2040 | 2040 | 1930 | 780 (40.4%) | 780 (40.4%) | 0 (0.0%) | 914 of 2012 (45.4%) | 2 |
| tip-a | tip | 10 | 2040 | 2040 | 2040 | 1990 | 474 (23.8%) | 474 (23.8%) | 0 (0.0%) | 1262 of 2012 (62.7%) | 3 |
| tip-a | tip | 32 | 2040 | 2040 | 2040 | 2006 | 162 (8.1%) | 162 (8.1%) | 0 (0.0%) | 1718 of 2012 (85.4%) | 5 |
| tip-b | tip | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 1276 (100.0%) | 0 (0.0%) | 306 of 2012 (15.2%) | 1 |
| tip-b | tip | 2 | 2040 | 2040 | 2040 | 1712 | 1142 (66.7%) | 1142 (66.7%) | 0 (0.0%) | 508 of 2012 (25.2%) | 1 |
| tip-b | tip | 5 | 2040 | 2040 | 2040 | 1930 | 780 (40.4%) | 780 (40.4%) | 0 (0.0%) | 914 of 2012 (45.4%) | 2 |
| tip-b | tip | 10 | 2040 | 2040 | 2040 | 1990 | 474 (23.8%) | 474 (23.8%) | 0 (0.0%) | 1262 of 2012 (62.7%) | 3 |
| tip-b | tip | 32 | 2040 | 2040 | 2040 | 2006 | 162 (8.1%) | 162 (8.1%) | 0 (0.0%) | 1718 of 2012 (85.4%) | 5 |
| proto-tip | tip | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 1276 (100.0%) | 0 (0.0%) | 306 of 2012 (15.2%) | 1 |
| proto-tip | tip | 2 | 2040 | 2040 | 2040 | 1712 | 1142 (66.7%) | 1142 (66.7%) | 0 (0.0%) | 508 of 2012 (25.2%) | 1 |
| proto-tip | tip | 5 | 2040 | 2040 | 2040 | 1930 | 780 (40.4%) | 780 (40.4%) | 0 (0.0%) | 914 of 2012 (45.4%) | 2 |
| proto-tip | tip | 10 | 2040 | 2040 | 2040 | 1990 | 474 (23.8%) | 474 (23.8%) | 0 (0.0%) | 1262 of 2012 (62.7%) | 3 |
| proto-tip | tip | 32 | 2040 | 2040 | 2040 | 2006 | 162 (8.1%) | 162 (8.1%) | 0 (0.0%) | 1718 of 2012 (85.4%) | 5 |
| proto-sources | sources | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 638 (50.0%) | 638 (50.0%) | 1002 of 2012 (49.8%) | 1 |
| proto-sources | sources | 2 | 2040 | 2040 | 2040 | 1712 | 1119 (65.4%) | 571 (33.4%) | 548 (32.0%) | 1297 of 2012 (64.5%) | 1 |
| proto-sources | sources | 5 | 2040 | 2040 | 2040 | 1930 | 763 (39.5%) | 390 (20.2%) | 373 (19.3%) | 1588 of 2012 (78.9%) | 1 |
| proto-sources | sources | 10 | 2040 | 2040 | 2040 | 1990 | 505 (25.4%) | 237 (11.9%) | 268 (13.5%) | 1763 of 2012 (87.6%) | 1 |
| proto-sources | sources | 32 | 2040 | 2040 | 2040 | 2006 | 181 (9.0%) | 81 (4.0%) | 100 (5.0%) | 1931 of 2012 (96.0%) | 1 |
| proto-rr-a | round-robin | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 638 (50.0%) | 638 (50.0%) | 1002 of 2012 (49.8%) | 1 |
| proto-rr-a | round-robin | 2 | 2040 | 2040 | 2040 | 1712 | 195 (11.4%) | 100 (5.8%) | 95 (5.5%) | 1768 of 2012 (87.9%) | 1 |
| proto-rr-a | round-robin | 5 | 2040 | 2040 | 2040 | 1930 | 15 (0.8%) | 5 (0.3%) | 10 (0.5%) | 1973 of 2012 (98.1%) | 1 |
| proto-rr-a | round-robin | 10 | 2040 | 2040 | 2040 | 1990 | 2 (0.1%) | 0 (0.0%) | 2 (0.1%) | 2000 of 2012 (99.4%) | 1 |
| proto-rr-a | round-robin | 32 | 2040 | 2040 | 2040 | 2006 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2012 of 2012 (100.0%) | 2 |
| proto-rr-b | round-robin | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 638 (50.0%) | 638 (50.0%) | 1002 of 2012 (49.8%) | 1 |
| proto-rr-b | round-robin | 2 | 2040 | 2040 | 2040 | 1712 | 195 (11.4%) | 100 (5.8%) | 95 (5.5%) | 1768 of 2012 (87.9%) | 1 |
| proto-rr-b | round-robin | 5 | 2040 | 2040 | 2040 | 1930 | 15 (0.8%) | 5 (0.3%) | 10 (0.5%) | 1973 of 2012 (98.1%) | 1 |
| proto-rr-b | round-robin | 10 | 2040 | 2040 | 2040 | 1990 | 2 (0.1%) | 0 (0.0%) | 2 (0.1%) | 2000 of 2012 (99.4%) | 1 |
| proto-rr-b | round-robin | 32 | 2040 | 2040 | 2040 | 2006 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2012 of 2012 (100.0%) | 2 |
| proto-ls-a | least-served | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 638 (50.0%) | 638 (50.0%) | 1002 of 2012 (49.8%) | 1 |
| proto-ls-a | least-served | 2 | 2040 | 2040 | 2040 | 1712 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 1868 of 2012 (92.8%) | 1 |
| proto-ls-a | least-served | 5 | 2040 | 2040 | 2040 | 1930 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 1978 of 2012 (98.3%) | 1 |
| proto-ls-a | least-served | 10 | 2040 | 2040 | 2040 | 1990 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2000 of 2012 (99.4%) | 1 |
| proto-ls-a | least-served | 32 | 2040 | 2040 | 2040 | 2006 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2012 of 2012 (100.0%) | 2 |
| proto-ls-b | least-served | 1 | 2040 | 2040 | 2040 | 1276 | 1276 (100.0%) | 638 (50.0%) | 638 (50.0%) | 1002 of 2012 (49.8%) | 1 |
| proto-ls-b | least-served | 2 | 2040 | 2040 | 2040 | 1712 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 1868 of 2012 (92.8%) | 1 |
| proto-ls-b | least-served | 5 | 2040 | 2040 | 2040 | 1930 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 1978 of 2012 (98.3%) | 1 |
| proto-ls-b | least-served | 10 | 2040 | 2040 | 2040 | 1990 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2000 of 2012 (99.4%) | 1 |
| proto-ls-b | least-served | 32 | 2040 | 2040 | 2040 | 2006 | 0 (0.0%) | 0 (0.0%) | 0 (0.0%) | 2012 of 2012 (100.0%) | 2 |

Answers that are not their rule's list or break the audit: 0.

## 3. The same by the words of the question (limits 5 and 10) and by the order of `sources`

| run | limit | words | Finds | both hold | one source alone | no live record | no memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | 5 | 1 | 1212 | 1212 | 498 (41.1%) | 498 | 0 |
| tip-a | 5 | 2 | 270 | 230 | 94 (40.9%) | 94 | 0 |
| tip-a | 5 | 3 | 282 | 242 | 90 (37.2%) | 90 | 0 |
| tip-a | 5 | 4 | 276 | 246 | 98 (39.8%) | 98 | 0 |
| tip-a | 10 | 1 | 1212 | 1212 | 246 (20.3%) | 246 | 0 |
| tip-a | 10 | 2 | 270 | 244 | 70 (28.7%) | 70 | 0 |
| tip-a | 10 | 3 | 282 | 268 | 76 (28.4%) | 76 | 0 |
| tip-a | 10 | 4 | 276 | 266 | 82 (30.8%) | 82 | 0 |
| proto-sources | 5 | 1 | 1212 | 1212 | 494 (40.8%) | 249 | 245 |
| proto-sources | 5 | 2 | 270 | 230 | 94 (40.9%) | 47 | 47 |
| proto-sources | 5 | 3 | 282 | 242 | 85 (35.1%) | 45 | 40 |
| proto-sources | 5 | 4 | 276 | 246 | 90 (36.6%) | 49 | 41 |
| proto-sources | 10 | 1 | 1212 | 1212 | 267 (22.0%) | 123 | 144 |
| proto-sources | 10 | 2 | 270 | 244 | 79 (32.4%) | 35 | 44 |
| proto-sources | 10 | 3 | 282 | 268 | 79 (29.5%) | 38 | 41 |
| proto-sources | 10 | 4 | 276 | 266 | 80 (30.1%) | 41 | 39 |
| proto-rr-a | 5 | 1 | 1212 | 1212 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 5 | 2 | 270 | 230 | 3 (1.3%) | 0 | 3 |
| proto-rr-a | 5 | 3 | 282 | 242 | 5 (2.1%) | 2 | 3 |
| proto-rr-a | 5 | 4 | 276 | 246 | 7 (2.8%) | 3 | 4 |
| proto-rr-a | 10 | 1 | 1212 | 1212 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 10 | 2 | 270 | 244 | 1 (0.4%) | 0 | 1 |
| proto-rr-a | 10 | 3 | 282 | 268 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 10 | 4 | 276 | 266 | 1 (0.4%) | 0 | 1 |
| proto-ls-a | 5 | 1 | 1212 | 1212 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 2 | 270 | 230 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 3 | 282 | 242 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | 4 | 276 | 246 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 1 | 1212 | 1212 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 2 | 270 | 244 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 3 | 282 | 268 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | 4 | 276 | 266 | 0 (0.0%) | 0 | 0 |

| run | limit | `sources` | Finds | both hold | one source alone | no live record | no memory |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip-a | 2 | memory, host_records | 1020 | 856 | 571 (66.7%) | 571 | 0 |
| tip-a | 2 | host_records, memory | 1020 | 856 | 571 (66.7%) | 571 | 0 |
| tip-a | 5 | memory, host_records | 1020 | 965 | 390 (40.4%) | 390 | 0 |
| tip-a | 5 | host_records, memory | 1020 | 965 | 390 (40.4%) | 390 | 0 |
| tip-a | 10 | memory, host_records | 1020 | 995 | 237 (23.8%) | 237 | 0 |
| tip-a | 10 | host_records, memory | 1020 | 995 | 237 (23.8%) | 237 | 0 |
| tip-a | 32 | memory, host_records | 1020 | 1003 | 81 (8.1%) | 81 | 0 |
| tip-a | 32 | host_records, memory | 1020 | 1003 | 81 (8.1%) | 81 | 0 |
| proto-sources | 2 | memory, host_records | 1020 | 856 | 571 (66.7%) | 571 | 0 |
| proto-sources | 2 | host_records, memory | 1020 | 856 | 548 (64.0%) | 0 | 548 |
| proto-sources | 5 | memory, host_records | 1020 | 965 | 390 (40.4%) | 390 | 0 |
| proto-sources | 5 | host_records, memory | 1020 | 965 | 373 (38.7%) | 0 | 373 |
| proto-sources | 10 | memory, host_records | 1020 | 995 | 237 (23.8%) | 237 | 0 |
| proto-sources | 10 | host_records, memory | 1020 | 995 | 268 (26.9%) | 0 | 268 |
| proto-sources | 32 | memory, host_records | 1020 | 1003 | 81 (8.1%) | 81 | 0 |
| proto-sources | 32 | host_records, memory | 1020 | 1003 | 100 (10.0%) | 0 | 100 |
| proto-rr-a | 2 | memory, host_records | 1020 | 856 | 100 (11.7%) | 100 | 0 |
| proto-rr-a | 2 | host_records, memory | 1020 | 856 | 95 (11.1%) | 0 | 95 |
| proto-rr-a | 5 | memory, host_records | 1020 | 965 | 5 (0.5%) | 5 | 0 |
| proto-rr-a | 5 | host_records, memory | 1020 | 965 | 10 (1.0%) | 0 | 10 |
| proto-rr-a | 10 | memory, host_records | 1020 | 995 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 10 | host_records, memory | 1020 | 995 | 2 (0.2%) | 0 | 2 |
| proto-rr-a | 32 | memory, host_records | 1020 | 1003 | 0 (0.0%) | 0 | 0 |
| proto-rr-a | 32 | host_records, memory | 1020 | 1003 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 2 | memory, host_records | 1020 | 856 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 2 | host_records, memory | 1020 | 856 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | memory, host_records | 1020 | 965 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 5 | host_records, memory | 1020 | 965 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | memory, host_records | 1020 | 995 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 10 | host_records, memory | 1020 | 995 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 32 | memory, host_records | 1020 | 1003 | 0 (0.0%) | 0 | 0 |
| proto-ls-a | 32 | host_records, memory | 1020 | 1003 | 0 (0.0%) | 0 | 0 |

## 4. Runs against each other

- tip-a against tip-b (the tip's build twice): 0 of 10200 answers differ in their results.
- proto-tip against tip-a (the prototype's build with no variable against the tip's build): 0 differ.
- proto-rr-a against proto-rr-b (round-robin twice): 0 differ.
- proto-ls-a against proto-ls-b (least-served twice): 0 differ.
- proto-sources against tip-a: 6281 differ; proto-rr-a against tip-a: 7975 differ; proto-ls-a against tip-a: 7959 differ; proto-ls-a against proto-rr-a: 2182 differ.
- tip-a: the order of `sources` changes the results of 0 of 5100 pairs of Finds.
- proto-sources: the order of `sources` changes the results of 4423 of 5100 pairs of Finds.
- proto-rr-a: the order of `sources` changes the results of 4423 of 5100 pairs of Finds.
- proto-ls-a: the order of `sources` changes the results of 4030 of 5100 pairs of Finds.

## 5. The ties the cut meets

| words | questions | memories that hold the most terms held by any memory (median, 90th, most) | live records sent that hold the most terms held by any (median, 90th, most) | questions in which both sources' best records hold equally many terms |
| --- | --- | --- | --- | --- |
| 1 | 606 | 3, 16, 79 | 3, 20, 94 | 606 (100.0%) |
| 2 | 135 | 2, 20, 53 | 3, 23, 92 | 29 (21.5%) |
| 3 | 141 | 1, 19, 64 | 1, 20, 100 | 2 (1.4%) |
| 4 | 138 | 1, 16, 57 | 1, 19, 95 | 1 (0.7%) |

## 6. The time of a spanning Find, from the gateway's log (`duration_us`)

| run | Finds | median | 95th | 99th | mean |
| --- | --- | --- | --- | --- | --- |
| tip-a | 10200 | 1052 us | 1956 us | 2355 us | 1147 us |
| tip-b | 10200 | 1122 us | 2040 us | 2425 us | 1212 us |
| proto-tip | 10200 | 1145 us | 2040 us | 2430 us | 1231 us |
| proto-sources | 10200 | 1061 us | 1690 us | 2339 us | 1117 us |
| proto-rr-a | 10200 | 1128 us | 1818 us | 2116 us | 1182 us |
| proto-rr-b | 10200 | 1149 us | 1852 us | 2145 us | 1207 us |
| proto-ls-a | 10200 | 1155 us | 1859 us | 2115 us | 1205 us |
| proto-ls-b | 10200 | 1157 us | 1845 us | 2099 us | 1203 us |

The same by the count of memories among the results, limit 32 alone (a memory in the cut has its key looked up at the daemon; a live record costs no call):

| run | memories among the results | Finds | median |
| --- | --- | --- | --- |
| tip-a | 0 | 6 | 554 us |
| tip-a | 1 to 4 | 750 | 917 us |
| tip-a | 5 to 16 | 592 | 1231 us |
| tip-a | 17 to 32 | 692 | 2181 us |
| tip-b | 0 | 6 | 574 us |
| tip-b | 1 to 4 | 750 | 991 us |
| tip-b | 5 to 16 | 592 | 1331 us |
| tip-b | 17 to 32 | 692 | 2259 us |
| proto-ls-a | 0 | 6 | 581 us |
| proto-ls-a | 1 to 4 | 750 | 1054 us |
| proto-ls-a | 5 to 16 | 1132 | 1683 us |
| proto-ls-a | 17 to 32 | 152 | 1990 us |

Three rounds on one daemon (the prototype's build), each round the tip's gateway, then the prototype's gateway with no variable, then with `least-served`:

| round | the tip's gateway, median (95th) | the prototype's, no variable | the prototype's, least-served |
| --- | --- | --- | --- |

## 7. A host's own merge of two Finds of one source each, by rank alone (run tip-a, each source at limit 32)

`out of order` counts the questions whose merged list, cut at the limit, holds a record with fewer of the question's terms ahead of one with more. `loses` counts those whose cut leaves out a record with more terms than one it keeps. The counts of terms are the model's, which no answer carries.

| the host's merge | limit | questions of two to four words with records of both sources | out of order | loses a record with more terms |
| --- | --- | --- | --- | --- |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 5 | 397 | 276 (69.5%) | 117 (29.5%) |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 10 | 397 | 292 (73.6%) | 90 (22.7%) |
| one of each in turn, memory first (also reciprocal rank fusion of two lists) | 32 | 397 | 305 (76.8%) | 10 (2.5%) |
| one of each in turn, live first | 5 | 397 | 287 (72.3%) | 107 (27.0%) |
| one of each in turn, live first | 10 | 397 | 314 (79.1%) | 90 (22.7%) |
| one of each in turn, live first | 32 | 397 | 321 (80.9%) | 10 (2.5%) |
| all memories, then the live records | 5 | 397 | 12 (3.0%) | 225 (56.7%) |
| all memories, then the live records | 10 | 397 | 36 (9.1%) | 222 (55.9%) |
| all memories, then the live records | 32 | 397 | 132 (33.2%) | 153 (38.5%) |
| by the count of terms, then in turn (needs the count) | 5 | 397 | 0 (0.0%) | 0 (0.0%) |
| by the count of terms, then in turn (needs the count) | 10 | 397 | 0 (0.0%) | 0 (0.0%) |
| by the count of terms, then in turn (needs the count) | 32 | 397 | 0 (0.0%) | 0 (0.0%) |

## 9. The host's page and the report's words (run tip-a)

- Questions for which the tracker holds more records with a word of the question than the page of 100 that the host sends: 70 of 1020 (the most held: 188 of 562).
- Spanning Finds whose report of `host_records` reads `complete`, `current`: 10200 of 10200.
- The reports of all spanning Finds, by source, outcome and freshness: memory complete current: 10200; host_records complete current: 10200.

## 10. The places each source gets, and each source's own first record

Over the Finds in which both sources hold a record with a term of the question. `first` is the source's first record of its most terms, in its own order.

| run | limit | Finds | memories a Find, mean | live records a Find, mean | the memory's first is a result | the live source's first is a result |
| --- | --- | --- | --- | --- | --- | --- |
| tip-a | 1 | 2006 | 0.82 | 0.18 | 1648 (82.2%) | 302 (15.1%) |
| tip-a | 2 | 2006 | 1.57 | 0.43 | 1856 (92.5%) | 502 (25.0%) |
| tip-a | 5 | 2006 | 3.38 | 1.22 | 1964 (97.9%) | 908 (45.3%) |
| tip-a | 10 | 2006 | 5.69 | 2.38 | 2002 (99.8%) | 1256 (62.6%) |
| tip-a | 32 | 2006 | 12.52 | 6.20 | 2006 (100.0%) | 1712 (85.3%) |
| proto-sources | 1 | 2006 | 0.50 | 0.50 | 1010 (50.3%) | 996 (49.7%) |
| proto-sources | 2 | 2006 | 1.01 | 0.99 | 1308 (65.2%) | 1291 (64.4%) |
| proto-sources | 5 | 2006 | 2.32 | 2.29 | 1591 (79.3%) | 1582 (78.9%) |
| proto-sources | 10 | 2006 | 4.03 | 4.05 | 1734 (86.4%) | 1757 (87.6%) |
| proto-sources | 32 | 2006 | 8.97 | 9.75 | 1906 (95.0%) | 1925 (96.0%) |
| proto-rr-a | 1 | 2006 | 0.50 | 0.50 | 1010 (50.3%) | 996 (49.7%) |
| proto-rr-a | 2 | 2006 | 1.00 | 1.00 | 1761 (87.8%) | 1762 (87.8%) |
| proto-rr-a | 5 | 2006 | 2.30 | 2.30 | 1954 (97.4%) | 1967 (98.1%) |
| proto-rr-a | 10 | 2006 | 4.06 | 4.02 | 2000 (99.7%) | 1994 (99.4%) |
| proto-rr-a | 32 | 2006 | 9.18 | 9.54 | 2006 (100.0%) | 2006 (100.0%) |
| proto-ls-a | 1 | 2006 | 0.50 | 0.50 | 1010 (50.3%) | 996 (49.7%) |
| proto-ls-a | 2 | 2006 | 1.00 | 1.00 | 1856 (92.5%) | 1862 (92.8%) |
| proto-ls-a | 5 | 2006 | 2.30 | 2.30 | 1964 (97.9%) | 1972 (98.3%) |
| proto-ls-a | 10 | 2006 | 4.09 | 3.99 | 2002 (99.8%) | 1994 (99.4%) |
| proto-ls-a | 32 | 2006 | 9.28 | 9.44 | 2006 (100.0%) | 2006 (100.0%) |
