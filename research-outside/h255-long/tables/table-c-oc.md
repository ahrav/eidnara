
| OpenCode | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 322k | 390k | 391k | 379k | 359k | level | 3% | 339k | 497k | level |
| request, bytes (largest) | 583k | 580k | 573k | 543k | 501k | level | 6% | 495k | 673k | level |
| system text, bytes | 18828 | 18828 | 18828 | 18828 | 18828 | level | 0 | 9516 | 9516 | level |
| tool descriptions, bytes | 31822 | 31822 | 31822 | 31822 | 31822 | level | 0 | 22262 | 22262 | level |
| m0 (history and memory block), bytes | 11785 | 43309 | 56762 | 60647 | 61723 | level | -0% | - | - | - |
| m1 (what is new since m0), bytes | 43 | 43 | 43 | 43 | 43 | level | 0 | - | - | - |
| memory block, bytes | 485 | 2526 | 5092 | 7658 | 8454 | a line | 0 | - | - | - |
| history, bytes | 11370 | 41127 | 52319 | 53591 | 54003 | level | -0% | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 2934k | 2850k | 2397k | 3169k | 3273k | faster than a line | -1% | 3649k | 3759k | level |
| turn, ms (median) | 229.8 | 532 | 793.2 | 1117.9 | 1422.7 | a line | -0% | 131.8 | 1224.4 | a line |
| turn, ms (95th) | 468.9 | 1402.9 | 1374.7 | 1890.9 | 2387.1 | a line | -0% | 274 | 2023.8 | a line |
| turn, ms (longest) | 509.8 | 3828.6 | 1442.9 | 1955.4 | 2474.4 | grows late | 1% | 410.4 | 2511.2 | a line |
| typed text to request, ms (median) | 90.1 | 190 | 270.8 | 385 | 499.5 | a line | 0% | 44.2 | 417.2 | a line |
| answer to next request, ms (median) | 111.9 | 213.5 | 304.4 | 396.8 | 495.7 | a line | 0% | 64.4 | 422.3 | a line |
| answer to next request, ms (95th) | 144.1 | 656.7 | 334.4 | 440.3 | 533.4 | faster than a line | 1% | 82.1 | 464 | a line |
| harness work in 100 turns, s | 20.9 | 54.2 | 60.7 | 84.6 | 104.5 | a line | 0 | 11.9 | 88.2 | a line |
| daemon pass, ms (median) | 19 | 36.7 | 34.8 | 37.2 | 41.7 | faster than a line | -0% | - | - | - |
| daemon pass, ms (95th) | 29.6 | 257.4 | 48.6 | 48.5 | 55 | level | -6% | - | - | - |
| daemon pass, ms (longest) | 38.5 | 2348.3 | 58.1 | 67.3 | 84.3 | level | -17% | - | - | - |
| summary calls so far | 12 | 84 | 176 | 270 | 368 | a line | 1% | - | - | - |
| summary calls in 100 turns | 12 | 17 | 19 | 19 | 21 | level | 5% | - | - | - |
| summary tokens in 100 turns | 370k | 533k | 592k | 578k | 654k | level | 5% | - | - | - |
| extraction calls in 100 turns | 101 | 111 | 100 | 100 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 403k | 539k | 603k | 716k | 751k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 773k | 1072k | 1195k | 1294k | 1405k | a line | 2% | - | - | - |
| the conversation's tokens in 100 turns | 20.0M | 23.6M | 23.6M | 22.7M | 22.0M | level | 1% | 19.2M | 27.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 0 | 12 | a line |
| daemon resident, MB | 151 | 201 | 227 | 234 | 259 | faster than a line | 2% | - | - | - |
| daemon descriptors | 56 | 120 | 128 | 190 | 187 | faster than a line | -3% | - | - | - |
| daemon threads | 17 | 19 | 18 | 19 | 17 | level | 6% | - | - | - |
| daemon CPU in 100 turns, s | 11.7 | 17.3 | 19.4 | 21.8 | 24.5 | faster than a line | 2% | - | - | - |
| harness resident, MB | 898 | 1010 | 832 | 806 | 857 | level | 32% | 758 | 842 | level |
| harness descriptors | 67 | 68 | 50 | 52 | 50 | level | 0 | 42 | 26 | level |
| harness threads | 90 | 89 | 76 | 77 | 77 | level | 0 | 83 | 73 | level |
| harness CPU in 100 turns, s | 46.7 | 71.2 | 111.8 | 166 | 198.5 | a line | -1% | 29.2 | 189.8 | a line |
| memory store, bytes | 4235k | 16.5M | 31.8M | 47.3M | 62.7M | a line | 0% | - | - | - |
| memory store's log, bytes | 4433k | 5026k | 5026k | 5026k | 5026k | level | 0% | - | - | - |
| kernel store, bytes | 1479k | 3895k | 7176k | 10.5M | 13.9M | a line | 1% | - | - | - |
| kernel store's log, bytes | 4207k | 4207k | 4750k | 4750k | 4750k | level | 1% | - | - | - |
| daemon's log, bytes | 382k | 1924k | 3854k | 5787k | 7721k | a line | 0% | - | - | - |
| plugin's log, bytes | 809k | 4040k | 8079k | 12.1M | 16.1M | a line | 0% | - | - | - |
| harness's session store, bytes | 12.2M | 42.7M | 80.7M | 119.1M | 157.9M | a line | 0% | 13.7M | 191.6M | a line |
| other files of the product, bytes | 294.0M | 294.7M | 294.0M | 294.7M | 294.0M | level | 0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 2 | 18 | 38 | 58 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 4 | 1 | falls |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 0 | 79 | a line |
