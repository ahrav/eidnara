
| OpenCode | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 322k | 390k | 391k | 383k | 373k | level | -0% | 339k | 497k | level |
| request, bytes (largest) | 583k | 580k | 573k | 567k | 528k | level | -0% | 495k | 673k | level |
| system text, bytes | 18828 | 18828 | 18828 | 18828 | 18828 | level | 0 | 9516 | 9516 | level |
| tool descriptions, bytes | 31822 | 31822 | 31822 | 31822 | 31822 | level | 0 | 22262 | 22262 | level |
| m0 (history and memory block), bytes | 11785 | 43309 | 56762 | 60796 | 61573 | level | 0 | - | - | - |
| m1 (what is new since m0), bytes | 43 | 43 | 43 | 43 | 43 | level | 0 | - | - | - |
| memory block, bytes | 485 | 2526 | 5092 | 7658 | 8454 | a line | 0 | - | - | - |
| history, bytes | 11370 | 41127 | 52319 | 53760 | 53774 | level | 0 | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 2925k | 2850k | 2397k | 3202k | 3353k | faster than a line | -0% | 3649k | 3759k | level |
| turn, ms (median) | 275 | 476.7 | 797.3 | 1096.5 | 1410.7 | a line | 1% | 131.8 | 1224.4 | a line |
| turn, ms (95th) | 886.5 | 868.5 | 1341.1 | 1865 | 2385.8 | a line | -2% | 274 | 2023.8 | a line |
| turn, ms (longest) | 2892.2 | 1296.2 | 1454.4 | 1922.5 | 2436.5 | a line | 4% | 410.4 | 2511.2 | a line |
| typed text to request, ms (median) | 101.8 | 176.4 | 273.8 | 378.7 | 502 | a line | -0% | 44.2 | 417.2 | a line |
| answer to next request, ms (median) | 122.9 | 199.8 | 307.7 | 397 | 492.4 | a line | 1% | 64.4 | 422.3 | a line |
| answer to next request, ms (95th) | 356.6 | 229.7 | 345.2 | 438.6 | 535.4 | a line | 0% | 82.1 | 464 | a line |
| harness work in 100 turns, s | 29.9 | 40.4 | 61.2 | 83.7 | 104.3 | a line | 0% | 11.9 | 88.2 | a line |
| daemon pass, ms (median) | 24.1 | 31.9 | 35.8 | 36.3 | 41.1 | faster than a line | 1% | - | - | - |
| daemon pass, ms (95th) | 85.1 | 43.4 | 48.5 | 49.6 | 52.9 | faster than a line | 3% | - | - | - |
| daemon pass, ms (longest) | 1046.2 | 80.8 | 62.4 | 54.3 | 61.9 | level | 11% | - | - | - |
| summary calls so far | 12 | 84 | 175 | 268 | 366 | a line | -0% | - | - | - |
| summary calls in 100 turns | 12 | 17 | 19 | 20 | 22 | level | 0 | - | - | - |
| summary tokens in 100 turns | 369k | 530k | 589k | 608k | 685k | level | -0% | - | - | - |
| extraction calls in 100 turns | 111 | 100 | 100 | 100 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 438k | 490k | 603k | 716k | 751k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 807k | 1020k | 1192k | 1325k | 1436k | a line | -0% | - | - | - |
| the conversation's tokens in 100 turns | 19.9M | 23.6M | 23.6M | 23.0M | 22.2M | level | -0% | 19.2M | 27.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 0 | 12 | a line |
| daemon resident, MB | 151 | 192 | 218 | 230 | 256 | faster than a line | -3% | - | - | - |
| daemon descriptors | 57 | 119 | 128 | 187 | 186 | a line | -1% | - | - | - |
| daemon threads | 17 | 19 | 17 | 19 | 17 | level | 0 | - | - | - |
| daemon CPU in 100 turns, s | 12.1 | 16.9 | 19.4 | 23.3 | 25.1 | faster than a line | 1% | - | - | - |
| harness resident, MB | 1055 | 1086 | 764 | 749 | 954 | level | 8% | 758 | 842 | level |
| harness descriptors | 67 | 66 | 50 | 52 | 50 | level | 0 | 42 | 26 | level |
| harness threads | 98 | 96 | 77 | 78 | 77 | level | 0 | 83 | 73 | level |
| harness CPU in 100 turns, s | 49.2 | 66.8 | 112.9 | 163.8 | 197.3 | a line | 1% | 29.2 | 189.8 | a line |
| memory store, bytes | 3981k | 15.0M | 28.6M | 42.3M | 56.0M | a line | -0% | - | - | - |
| memory store's log, bytes | 4478k | 4730k | 4804k | 4874k | 4874k | level | 3% | - | - | - |
| kernel store, bytes | 1470k | 3936k | 7090k | 10.5M | 14.0M | a line | -1% | - | - | - |
| kernel store's log, bytes | 4437k | 4437k | 4598k | 4866k | 4866k | level | -5% | - | - | - |
| daemon's log, bytes | 382k | 1924k | 3854k | 5787k | 7720k | a line | -0% | - | - | - |
| plugin's log, bytes | 811k | 4040k | 8079k | 12.1M | 16.1M | a line | -0% | - | - | - |
| harness's session store, bytes | 12.3M | 42.8M | 80.6M | 119.0M | 158.0M | a line | -0% | 13.7M | 191.6M | a line |
| other files of the product, bytes | 294.0M | 294.7M | 294.0M | 294.6M | 294.0M | level | -0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 2 | 18 | 38 | 58 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 4 | 1 | falls |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 0 | 79 | a line |
