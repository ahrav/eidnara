OUTSIDE explore: the table of request by what left it, part 3 of 3 (each request at which something left)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system). Parts 1 and 2 (`OUTSIDE-explore-table-requests-1`, `-2`) hold the days turn by turn and say what the builds T, A and B, the arms and the days N and P are. This part is the same days as one row for every request of the conversation at which something left the request: what the request before held (tokens, and in brackets the heavy outputs that stood in it), what this one holds, how many outputs and tokens left between the two, by which hand, and how much of this request is shared with the one before it (read from an ideal prefix cache) and how much is new to it. A cell with no row had nothing leave; "the day" is the sum. Printed by `bun events.ts <cell> …` from the records `out/<cell>.json`.

Three things to read off it. (1) A batch of drops leaves the request with only its head shared, the system prompt and the tools (4,400 to 6,400 tokens in Pi, 12,800 to 14,300 in OpenCode): whatever the batch's size, the 48,000 to 55,000 tokens that stay behind it are new to the cache. (2) The harness's compaction takes 24 to 28 outputs at once and leaves a request of 17,700 to 26,600 tokens, for a call of its own of 14,000 to 16,300 tokens. (3) With `protected_tags` 5 a batch takes 11 to 13 outputs and leaves a request of 18,500 to 28,200 tokens, of which about 14,000 are new: it is the one setting under which the edit is cheaper than the compaction in the day with no pause.

### Pi

| cell | turn | the request before, tokens [outputs] | this request, tokens [outputs] | outputs that left | tokens that left | by | shared with the request before | new to the cache |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi-T-offc-N | 15 STEP 14 | 178293 [26] | 17724 [2] | 26 | 173689 | the harness's compaction (13409 + 1396 tokens of its own) | 4046 | 13603 |
| pi-T-offc-N | the day | | | 26 | 173689 | | | |
| pi-T-on-N | 16 STEP 15 | 193092 [28] | 18189 [2] | 28 | 188023 | the harness's compaction (14826 + 1424 tokens of its own) | 4442 | 13672 |
| pi-T-on-N | the day | | | 28 | 188023 | | | |
| pi-A-offce-N | 15 STEP 14 | 179504 [26] | 18190 [2] | 26 | 174434 | the harness's compaction (13715 + 1424 tokens of its own) | 4443 | 13672 |
| pi-A-offce-N | the day | | | 26 | 174434 | | | |
| pi-B-offce-N | 8 STEP 8 | 98257 [14] | 58410 [8] | 6 | 39847 | a drop | 4481 | 53853 |
| pi-B-offce-N | 11 STEP 11 | 98910 [14] | 59061 [8] | 6 | 39849 | a drop | 4737 | 54250 |
| pi-B-offce-N | 15 STEP 14 | 106640 [15] | 53305 [7] | 8 | 53335 | a drop | 5064 | 48165 |
| pi-B-offce-N | 19 STEP 18 | 107767 [15] | 60641 [8] | 7 | 47126 | a drop | 5636 | 54930 |
| pi-B-offce-N | 23 STEP 21 | 108331 [15] | 54444 [7] | 8 | 53887 | a drop | 6088 | 48280 |
| pi-B-offce-N | the day | | | 35 | 234044 | | | |
| pi-B-offce-N-pt5 | 8 STEP 8 | 98258 [14] | 18530 [2] | 12 | 79728 | a drop | 4482 | 13972 |
| pi-B-offce-N-pt5 | 15 STEP 14 | 106375 [15] | 19426 [2] | 13 | 86949 | a drop | 5065 | 14285 |
| pi-B-offce-N-pt5 | 22 STEP 20 | 107749 [15] | 20148 [2] | 13 | 87601 | a drop | 5779 | 14294 |
| pi-B-offce-N-pt5 | the day | | | 38 | 254278 | | | |
| pi-T-offc-P | 15 STEP 14 | 178293 [26] | 17724 [2] | 26 | 173689 | the harness's compaction (13409 + 1396 tokens of its own) | 4046 | 13603 |
| pi-T-offc-P | the day | | | 26 | 173689 | | | |
| pi-T-on-P | 6 STEP 6 | 71446 [10] | 58176 [8] | 2 | 13270 | a drop | 4480 | 53621 |
| pi-T-on-P | 11 STEP 11 | 125486 [18] | 59060 [8] | 10 | 66426 | a drop, with a summary in the turn | 4520 | 54464 |
| pi-T-on-P | 12 LOOK 3 a 123 | 72614 [10] | 59315 [8] | 2 | 13299 | a drop | 4407 | 54833 |
| pi-T-on-P | 16 STEP 15 | 106762 [15] | 53477 [7] | 8 | 53285 | a drop, with a summary in the turn | 5202 | 48200 |
| pi-T-on-P | 20 LOOK 11 b 200 | 107942 [15] | 60815 [8] | 7 | 47127 | a drop, with a summary in the turn | 4455 | 56285 |
| pi-T-on-P | 21 STEP 19 | 67568 [9] | 54048 [7] | 2 | 13520 | a drop | 4440 | 49533 |
| pi-T-on-P | 25 STEP 23 | 108401 [15] | 61237 [8] | 7 | 47164 | a drop, with a summary in the turn | 6275 | 54886 |
| pi-T-on-P | the day | | | 38 | 254091 | | | |
| pi-A-offce-P | 6 STEP 6 | 71447 [10] | 58177 [8] | 2 | 13270 | a drop | 4481 | 53621 |
| pi-A-offce-P | 11 STEP 11 | 125487 [18] | 59060 [8] | 10 | 66427 | a drop | 4521 | 54464 |
| pi-A-offce-P | 16 STEP 15 | 120228 [17] | 53647 [7] | 10 | 66581 | a drop | 5064 | 48508 |
| pi-A-offce-P | 21 STEP 19 | 114900 [16] | 54542 [7] | 9 | 60358 | a drop | 5968 | 48499 |
| pi-A-offce-P | the day | | | 31 | 206636 | | | |
| pi-B-offce-P | 6 STEP 6 | 71447 [10] | 58177 [8] | 2 | 13270 | a drop | 4481 | 53621 |
| pi-B-offce-P | 9 STEP 9 | 98494 [14] | 58656 [8] | 6 | 39838 | a drop | 4521 | 54059 |
| pi-B-offce-P | 11 STEP 11 | 85682 [12] | 59126 [8] | 4 | 26556 | a drop | 4846 | 54205 |
| pi-B-offce-P | 15 STEP 14 | 106704 [15] | 53369 [7] | 8 | 53335 | a drop | 5064 | 48230 |
| pi-B-offce-P | 16 STEP 15 | 66926 [9] | 53482 [7] | 2 | 13444 | a drop | 5700 | 47707 |
| pi-B-offce-P | 20 LOOK 11 b 200 | 107947 [15] | 60820 [8] | 7 | 47127 | a drop | 5803 | 54943 |
| pi-B-offce-P | 21 STEP 19 | 67574 [9] | 54146 [7] | 2 | 13428 | a drop | 6263 | 47808 |
| pi-B-offce-P | 25 STEP 23 | 108632 [15] | 61467 [8] | 7 | 47165 | a drop | 6373 | 55019 |
| pi-B-offce-P | the day | | | 38 | 254163 | | | |

### OpenCode

| cell | turn | the request before, tokens [outputs] | this request, tokens [outputs] | outputs that left | tokens that left | by | shared with the request before | new to the cache |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| oc-T-offc-N | 13 STEP 12 | 172296 [24] | 25434 [2] | 24 | 159982 | the harness's compaction (14053 tokens of its own) | 11731 | 13644 |
| oc-T-offc-N | 25 STEP 23 | 180899 [25] | 25394 [2] | 25 | 168625 | the harness's compaction (14960 tokens of its own) | 11774 | 13562 |
| oc-T-offc-N | the day | | | 49 | 328607 | | | |
| oc-T-on-N | the day | | | 0 | 0 | | | |
| oc-A-offce-N | 13 STEP 12 | 174037 [24] | 26567 [2] | 24 | 160590 | the harness's compaction (15043 tokens of its own) | 12780 | 13728 |
| oc-A-offce-N | 24 STEP 22 | 169150 [23] | 26526 [2] | 23 | 155744 | the harness's compaction (14880 tokens of its own) | 12797 | 13670 |
| oc-A-offce-N | the day | | | 47 | 316334 | | | |
| oc-B-offce-N | 8 STEP 8 | 106483 [14] | 66662 [8] | 6 | 39821 | a drop | 12819 | 53784 |
| oc-B-offce-N | 11 STEP 11 | 107119 [14] | 67296 [8] | 6 | 39823 | a drop | 13062 | 54175 |
| oc-B-offce-N | 14 STEP 13 | 101185 [13] | 61285 [7] | 6 | 39900 | a drop | 13372 | 47854 |
| oc-B-offce-N | 17 STEP 16 | 102043 [13] | 68351 [8] | 5 | 33692 | a drop | 13682 | 54610 |
| oc-B-offce-N | 20 LOOK 11 b 200 | 109183 [14] | 68742 [8] | 6 | 40441 | a drop | 13943 | 54740 |
| oc-B-offce-N | 23 STEP 21 | 102738 [13] | 62289 [7] | 6 | 40449 | a drop | 14258 | 47972 |
| oc-B-offce-N | the day | | | 35 | 234126 | | | |
| oc-B-offce-N-pt5 | 8 STEP 8 | 106485 [14] | 26808 [2] | 12 | 79677 | a drop | 12821 | 13928 |
| oc-B-offce-N-pt5 | 14 STEP 13 | 100988 [13] | 27562 [2] | 11 | 73426 | a drop | 13374 | 14129 |
| oc-B-offce-N-pt5 | 20 LOOK 11 b 200 | 108987 [14] | 28194 [2] | 12 | 80793 | a drop | 13945 | 14190 |
| oc-B-offce-N-pt5 | the day | | | 35 | 233896 | | | |
| oc-T-offc-P | 13 STEP 12 | 172296 [24] | 25434 [2] | 24 | 159982 | the harness's compaction (14053 tokens of its own) | 11731 | 13644 |
| oc-T-offc-P | 25 STEP 23 | 180899 [25] | 25394 [2] | 25 | 168625 | the harness's compaction (14960 tokens of its own) | 11774 | 13562 |
| oc-T-offc-P | the day | | | 49 | 328607 | | | |
| oc-T-on-P | 6 STEP 6 | 79700 [10] | 66440 [8] | 2 | 13260 | a drop | 12817 | 53564 |
| oc-T-on-P | 11 STEP 11 | 133678 [18] | 67431 [8] | 10 | 66247 | a drop | 12848 | 54524 |
| oc-T-on-P | 13 STEP 12 | 87712 [11] | 68027 [8] | 5 | 32805 | a drop, with a summary in the turn | 12757 | 55210 |
| oc-T-on-P | 16 STEP 15 | 95176 [12] | 61629 [7] | 5 | 33547 | a drop | 13841 | 47728 |
| oc-T-on-P | 19 STEP 18 | 102391 [13] | 68838 [8] | 5 | 33553 | a drop | 12799 | 55981 |
| oc-T-on-P | 21 STEP 19 | 89167 [11] | 62260 [7] | 4 | 26907 | a drop | 12791 | 49410 |
| oc-T-on-P | 24 STEP 22 | 102973 [13] | 62521 [7] | 6 | 40452 | a drop | 14618 | 47844 |
| oc-T-on-P | the day | | | 37 | 246771 | | | |
| oc-A-offce-P | 6 STEP 6 | 79701 [10] | 66441 [8] | 2 | 13260 | a drop | 12819 | 53564 |
| oc-A-offce-P | 11 STEP 11 | 133680 [18] | 67433 [8] | 10 | 66247 | a drop | 12850 | 54524 |
| oc-A-offce-P | 16 STEP 15 | 128538 [17] | 62095 [7] | 10 | 66443 | a drop | 13593 | 48443 |
| oc-A-offce-P | 21 STEP 19 | 123286 [16] | 62950 [7] | 9 | 60336 | a drop | 14480 | 48411 |
| oc-A-offce-P | the day | | | 31 | 206286 | | | |
| oc-B-offce-P | 6 STEP 6 | 79701 [10] | 66441 [8] | 2 | 13260 | a drop | 12819 | 53564 |
| oc-B-offce-P | 9 STEP 9 | 106715 [14] | 66902 [8] | 6 | 39813 | a drop | 12859 | 53984 |
| oc-B-offce-P | 11 STEP 11 | 93900 [12] | 67360 [8] | 4 | 26540 | a drop | 13166 | 54136 |
| oc-B-offce-P | 14 STEP 13 | 101249 [13] | 61283 [7] | 6 | 39966 | a drop | 13372 | 47853 |
| oc-B-offce-P | 16 STEP 15 | 88400 [11] | 61431 [7] | 4 | 26969 | a drop | 13682 | 47690 |
| oc-B-offce-P | 19 STEP 18 | 102194 [13] | 68566 [8] | 5 | 33628 | a drop | 13883 | 54624 |
| oc-B-offce-P | 21 STEP 19 | 88894 [11] | 62004 [7] | 4 | 26890 | a drop | 14154 | 47791 |
| oc-B-offce-P | 24 STEP 22 | 102782 [13] | 62330 [7] | 6 | 40452 | a drop | 14362 | 47909 |
| oc-B-offce-P | the day | | | 37 | 247518 | | | |

**Limits.** As in part 1: two runs a cell for the matrix, a scripted model, tokens as bytes/4, an ideal prefix cache of mine that is cold behind a pause (the figure in the last two columns is the plain comparison of two requests and does not know of the pause). "Tokens that left" is the fall of the request with the turn's new outputs added back at 6,560 tokens each, so it is exact to a few dozen tokens of typed text.
