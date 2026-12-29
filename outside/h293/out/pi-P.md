### Pi, the day with four pauses longer than the cache's lifetime

| turn | typed | pi-T-offc-P | pi-T-on-P | pi-A-offce-P | pi-B-offce-P | pi-B-on-P |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 4.1k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] |
| 1 | STEP 1 | 17.4k [2] | 17.8k [2] | 17.9k [2] | 17.9k [2] | 17.8k [2] |
| 2 | STEP 2 | 30.8k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] |
| 3 | STEP 3 | 44.1k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] |
| 4 | STEP 4 | 57.4k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] |
| 5 | STEP 5 | 70.8k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] |
| 6 | STEP 6 | 84.1k [12] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) |
| 7 | STEP 7 | 97.5k [14] | 85.0k [12] | 85.0k [12] | 85.0k [12] | 85.0k [12] |
| 8 | STEP 8 | 110.8k [16] | 98.5k [14] | 98.5k [14] | 98.5k [14] | 98.5k [14] |
| 9 | STEP 9 | 124.1k [18] | 111.9k [16] | 111.9k [16] | 72.0k [10] | 72.0k [10] S |
| 10 | STEP 10 | 137.7k [20] | 125.5k [18] | 125.5k [18] | 85.7k [12] | 72.3k [10] |
| 11 | STEP 11 | 151.2k [22] (pause) | 72.6k [10] S (pause) | 72.6k [10] (pause) | 72.7k [10] (pause) | 72.6k [10] (pause) |
| 12 | LOOK 3 a 123 | 151.2k [22] | 66.0k [9] 2 | 79.3k [11] 2 | 79.4k [11] 2 | 79.3k [11] 2 |
| 13 | STEP 12 | 164.7k [24] | 79.6k [11] | 93.0k [13] | 93.0k [13] | 92.9k [13] |
| 14 | STEP 13 | 178.3k [26] | 93.2k [13] | 106.6k [15] | 106.7k [15] | 106.6k [15] |
| 15 | STEP 14 | 17.7k [2] C | 106.8k [15] | 120.2k [17] | 66.9k [9] | 66.8k [9] S |
| 16 | STEP 15 | 31.2k [4] (pause) | 67.0k [9] S (pause) | 67.2k [9] (pause) | 67.0k [9] (pause) | 66.9k [9] (pause) |
| 17 | STEP 16 | 44.8k [6] | 80.6k [11] | 80.8k [11] | 80.6k [11] | 80.4k [11] |
| 18 | STEP 17 | 58.3k [8] | 94.3k [13] | 94.5k [13] | 94.3k [13] | 94.0k [13] |
| 19 | STEP 18 | 71.8k [10] | 107.9k [15] | 108.1k [15] | 107.9k [15] | 107.6k [15] |
| 20 | LOOK 11 b 200 | 78.6k [11] 2 | 67.6k [9] S2 | 114.9k [16] 2 | 67.6k [9] 2 | 67.3k [9] S2 |
| 21 | STEP 19 | 92.1k [13] (pause) | 67.6k [9] (pause) | 68.1k [9] (pause) | 67.7k [9] (pause) | 67.3k [9] (pause) |
| 22 | STEP 20 | 105.7k [15] | 81.2k [11] | 81.7k [11] | 81.3k [11] | 80.9k [11] |
| 23 | STEP 21 | 119.2k [17] | 94.8k [13] | 95.4k [13] | 95.0k [13] | 94.5k [13] |
| 24 | STEP 22 | 132.7k [19] | 108.4k [15] | 109.0k [15] | 108.6k [15] | 108.1k [15] |
| 25 | STEP 23 | 146.3k [21] | 74.8k [10] S | 122.6k [17] | 75.0k [10] | 74.5k [10] S |
| | conversation requests | 50 | 51 | 51 | 51 | 51 |
| | tokens sent in them | 4348.7k | 3636.8k | 3940.2k | 3480.4k | 3445.6k |
| | largest request | 178.3k | 125.5k | 125.5k | 108.6k | 108.1k |
| | cached (shared prefix) | 3720.1k | 2913.7k | 3382.0k | 2710.5k | 2623.0k |
| | uncached | 624.9k | 719.3k | 554.4k | 766.1k | 818.8k |
| | priced: 1.25 x uncached + 0.1 x cached | 1153.1k | 1190.5k | 1031.2k | 1228.6k | 1285.8k |
| | requests that offered eidnara_reduce | 0 of 50 | 51 of 51 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 2 | 2 | 2 | 2 |
| | turns with no answer | 0 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | pi_compaction 2 (14.8k) | history_summarizer 4 (82.8k) | none | none | history_summarizer 4 (82.8k) |
| | memory_capture calls (tokens) | 27 (77.2k) | 27 (77.2k) | 26 (74.3k) | 27 (77.2k) | 26 (74.3k) |

