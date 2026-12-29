
| OpenCode | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 396k | 407k | 396k | 386k | 401k | level | 0 | 339k | 497k | level |
| request, bytes (largest) | 509k | 506k | 464k | 479k | 468k | level | 0 | 495k | 673k | level |
| system text, bytes | 18828 | 18828 | 18828 | 18828 | 18828 | level | 0 | 9516 | 9516 | level |
| tool descriptions, bytes | 31822 | 31822 | 31822 | 31822 | 31822 | level | 0 | 22262 | 22262 | level |
| m0 (history and memory block), bytes | 13730 | 44649 | 58934 | 61148 | 61584 | level | 0 | - | - | - |
| m1 (what is new since m0), bytes | 43 | 2051 | 43 | 43 | 43 | falls | 0 | - | - | - |
| memory block, bytes | 485 | 2526 | 5237 | 7803 | 8454 | a line | 0 | - | - | - |
| history, bytes | 13326 | 42474 | 54265 | 54095 | 53817 | level | 0 | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 4576k | 4840k | 4569k | 4629k | 4883k | level | 0 | 3649k | 3759k | level |
| turn, ms (median) | 230.9 | 437.1 | 789.4 | 1111.1 | 1420.3 | a line | 0% | 131.8 | 1224.4 | a line |
| turn, ms (95th) | 441.6 | 799.5 | 1412 | 1890.9 | 2376.1 | a line | 0% | 274 | 2023.8 | a line |
| turn, ms (longest) | 483.9 | 837.5 | 2036.2 | 1922.8 | 2445.2 | a line | 3% | 410.4 | 2511.2 | a line |
| typed text to request, ms (median) | 87.5 | 162.8 | 273.8 | 386.8 | 505 | a line | 0% | 44.2 | 417.2 | a line |
| answer to next request, ms (median) | 106.4 | 181.7 | 303.4 | 397.9 | 498.3 | a line | 0% | 64.4 | 422.3 | a line |
| answer to next request, ms (95th) | 127.4 | 205.3 | 431.3 | 441.9 | 542 | faster than a line | -1% | 82.1 | 464 | a line |
| harness work in 100 turns, s | 20.2 | 36.6 | 62.4 | 84.7 | 105.3 | a line | 0% | 11.9 | 88.2 | a line |
| daemon pass, ms (median) | 17.7 | 24.5 | 32.3 | 37.3 | 41.6 | a line | 2% | - | - | - |
| daemon pass, ms (95th) | 23.7 | 32.4 | 56.1 | 49.5 | 53.9 | grows late | 9% | - | - | - |
| daemon pass, ms (longest) | 43.9 | 38.1 | 256 | 60 | 67.2 | falls | 26% | - | - | - |
| summary calls so far | 15 | 95 | 192 | 292 | 391 | a line | 0 | - | - | - |
| summary calls in 100 turns | 15 | 20 | 19 | 21 | 20 | level | 0 | - | - | - |
| summary tokens in 100 turns | 459k | 628k | 585k | 627k | 589k | level | 0% | - | - | - |
| extraction calls in 100 turns | 101 | 100 | 100 | 100 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 403k | 490k | 603k | 716k | 751k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 862k | 1118k | 1188k | 1344k | 1340k | level | 0% | - | - | - |
| the conversation's tokens in 100 turns | 21.5M | 24.1M | 23.8M | 23.1M | 23.4M | level | 0 | 19.2M | 27.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 0 | 12 | a line |
| daemon resident, MB | 143 | 188 | 222 | 229 | 253 | a line | 3% | - | - | - |
| daemon descriptors | 57 | 123 | 133 | 166 | 190 | slows | -2% | - | - | - |
| daemon threads | 17 | 19 | 19 | 17 | 17 | level | 6% | - | - | - |
| daemon CPU in 100 turns, s | 12.9 | 16.8 | 18.8 | 22.2 | 24.8 | a line | -1% | - | - | - |
| harness resident, MB | 989 | 1041 | 754 | 823 | 936 | level | 9% | 758 | 842 | level |
| harness descriptors | 67 | 65 | 50 | 52 | 50 | level | 0 | 42 | 26 | level |
| harness threads | 92 | 91 | 77 | 78 | 77 | level | 0 | 83 | 73 | level |
| harness CPU in 100 turns, s | 45.7 | 65 | 113.6 | 167.1 | 199 | a line | 0% | 29.2 | 189.8 | a line |
| memory store, bytes | 4088k | 16.4M | 31.7M | 47.2M | 62.6M | a line | -0% | - | - | - |
| memory store's log, bytes | 4392k | 4676k | 4701k | 4701k | 4701k | level | 2% | - | - | - |
| kernel store, bytes | 1483k | 4043k | 7356k | 10.7M | 14.4M | a line | -0% | - | - | - |
| kernel store's log, bytes | 4145k | 4367k | 4614k | 4689k | 4689k | level | 1% | - | - | - |
| daemon's log, bytes | 384k | 1935k | 3872k | 5814k | 7753k | a line | -0% | - | - | - |
| plugin's log, bytes | 809k | 4033k | 8069k | 12.1M | 16.1M | a line | 0% | - | - | - |
| harness's session store, bytes | 12.3M | 42.7M | 80.6M | 119.0M | 158.0M | a line | 0% | 13.7M | 191.6M | a line |
| other files of the product, bytes | 294.0M | 294.6M | 294.0M | 294.0M | 294.0M | level | 0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 2 | 18 | 39 | 59 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 4 | 1 | falls |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 0 | 79 | a line |
