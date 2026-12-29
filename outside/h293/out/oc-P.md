### OpenCode, the day with four pauses longer than the cache's lifetime

| turn | typed | oc-T-offc-P | oc-T-on-P | oc-A-offce-P | oc-B-offce-P | oc-B-on-P |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 10.1k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] |
| 1 | STEP 1 | 25.1k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] |
| 2 | STEP 2 | 38.4k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] |
| 3 | STEP 3 | 51.8k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] |
| 4 | STEP 4 | 65.1k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] |
| 5 | STEP 5 | 78.4k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] |
| 6 | STEP 6 | 91.7k [12] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) |
| 7 | STEP 7 | 105.1k [14] | 93.3k [12] | 93.3k [12] | 93.3k [12] | 93.3k [12] |
| 8 | STEP 8 | 118.4k [16] | 106.7k [14] | 106.7k [14] | 106.7k [14] | 106.7k [14] |
| 9 | STEP 9 | 131.7k [18] | 120.1k [16] | 120.1k [16] | 80.3k [10] | 80.3k [10] |
| 10 | STEP 10 | 145.2k [20] | 133.7k [18] | 133.7k [18] | 93.9k [12] | 93.9k [12] |
| 11 | STEP 11 | 158.7k [22] (pause) | 81.0k [10] (pause) | 81.0k [10] (pause) | 80.9k [10] (pause) | 80.9k [10] (pause) |
| 12 | LOOK 3 a 123 | 158.8k [22] | 87.7k [11] 2 | 87.7k [11] 2 | 87.6k [11] 2 | 87.6k [11] 2 |
| 13 | STEP 12 | 25.4k [2] C | 68.0k [8] S | 101.3k [13] | 101.2k [13] | 101.2k [13] |
| 14 | STEP 13 | 38.9k [4] | 81.6k [10] | 114.9k [15] | 74.8k [9] | 74.7k [9] |
| 15 | STEP 14 | 52.5k [6] | 95.2k [12] | 128.5k [17] | 88.4k [11] | 88.3k [11] |
| 16 | STEP 15 | 66.0k [8] (pause) | 75.2k [9] (pause) | 75.6k [9] (pause) | 75.0k [9] (pause) | 74.8k [9] (pause) |
| 17 | STEP 16 | 79.5k [10] | 88.7k [11] | 89.2k [11] | 88.6k [11] | 88.4k [11] |
| 18 | STEP 17 | 93.0k [12] | 102.4k [13] S | 102.9k [13] | 102.2k [13] | 102.0k [13] |
| 19 | STEP 18 | 106.5k [14] | 82.4k [10] | 116.5k [15] | 82.1k [10] | 81.9k [10] |
| 20 | LOOK 11 b 200 | 113.3k [15] 2 | 89.2k [11] 2 | 123.3k [16] 2 | 88.9k [11] 2 | 88.7k [11] 2 |
| 21 | STEP 19 | 126.8k [17] (pause) | 75.8k [9] (pause) | 76.5k [9] (pause) | 75.6k [9] (pause) | 75.3k [9] (pause) |
| 22 | STEP 20 | 140.3k [19] | 89.4k [11] | 90.1k [11] | 89.1k [11] | 88.9k [11] |
| 23 | STEP 21 | 153.9k [21] | 103.0k [13] | 103.7k [13] | 102.8k [13] | 102.5k [13] |
| 24 | STEP 22 | 167.4k [23] | 76.1k [9] | 117.4k [15] | 75.9k [9] | 75.6k [9] |
| 25 | STEP 23 | 25.4k [2] C | 89.7k [11] | 131.0k [17] | 89.5k [11] | 89.2k [11] S |
| | conversation requests | 52 | 51 | 51 | 51 | 51 |
| | tokens sent in them | 4906.2k | 3887.1k | 4362.4k | 3729.2k | 3724.2k |
| | largest request | 180.9k | 133.7k | 133.7k | 106.7k | 106.7k |
| | cached (shared prefix) | 4159.1k | 3144.3k | 3763.5k | 2927.9k | 2923.7k |
| | uncached | 744.1k | 739.9k | 595.9k | 798.4k | 797.5k |
| | priced: 1.25 x uncached + 0.1 x cached | 1346.0k | 1239.3k | 1121.3k | 1290.7k | 1289.3k |
| | requests that offered eidnara_reduce | 0 of 52 | 51 of 51 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 2 | 2 | 2 | 2 |
| | turns with no answer | 0 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | oc_compaction 2 (29.0k) | history_summarizer 2 (42.1k) | none | none | history_summarizer 1 (21.0k) |
| | memory_capture calls (tokens) | 28 (84.1k) | 26 (78.2k) | 26 (78.2k) | 25 (75.2k) | 26 (78.2k) |

