
| OpenCode | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 396k | 407k | 396k | 396k | 400k | level | 0 | 339k | 497k | level |
| request, bytes (largest) | 508k | 506k | 475k | 476k | 465k | level | 0% | 495k | 673k | level |
| system text, bytes | 18828 | 18828 | 18828 | 18828 | 18828 | level | 0 | 9516 | 9516 | level |
| tool descriptions, bytes | 31822 | 31822 | 31822 | 31822 | 31822 | level | 0 | 22262 | 22262 | level |
| m0 (history and memory block), bytes | 13730 | 44649 | 56284 | 55915 | 55681 | level | 0 | - | - | - |
| m1 (what is new since m0), bytes | 43 | 2051 | 43 | 43 | 1087 | falls | 0 | - | - | - |
| memory block, bytes | 485 | 2526 | 2545 | 2568 | 2567 | level | 0 | - | - | - |
| history, bytes | 13326 | 42474 | 54308 | 54037 | 53720 | level | 0 | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 4575k | 4839k | 4243k | 5278k | 5498k | level | 0% | 3649k | 3759k | level |
| turn, ms (median) | 221.8 | 439 | 771 | 1106.4 | 1438.1 | a line | -1% | 131.8 | 1224.4 | a line |
| turn, ms (95th) | 434.7 | 801.6 | 1338 | 1888.7 | 2398.1 | a line | -1% | 274 | 2023.8 | a line |
| turn, ms (longest) | 529.3 | 829.8 | 1403.6 | 1937.9 | 2512.8 | level | -2% | 410.4 | 2511.2 | a line |
| typed text to request, ms (median) | 83.7 | 160.8 | 269.3 | 387.6 | 509.3 | a line | 0% | 44.2 | 417.2 | a line |
| answer to next request, ms (median) | 105.9 | 179.4 | 293 | 399.5 | 502.2 | a line | -1% | 64.4 | 422.3 | a line |
| answer to next request, ms (95th) | 128.1 | 209.8 | 323.5 | 440.1 | 543.1 | slows | -1% | 82.1 | 464 | a line |
| harness work in 100 turns, s | 19.7 | 36.4 | 59.3 | 84.9 | 106 | a line | -0% | 11.9 | 88.2 | a line |
| daemon pass, ms (median) | 17.4 | 24.2 | 29.9 | 35 | 38.7 | a line | -1% | - | - | - |
| daemon pass, ms (95th) | 22.9 | 31.7 | 38 | 45.6 | 50.2 | falls | 3% | - | - | - |
| daemon pass, ms (longest) | 35.1 | 42.6 | 49.6 | 55 | 69.6 | falls | -1% | - | - | - |
| summary calls so far | 15 | 95 | 191 | 291 | 391 | a line | 0 | - | - | - |
| summary calls in 100 turns | 15 | 20 | 18 | 21 | 20 | level | 0 | - | - | - |
| summary tokens in 100 turns | 458k | 621k | 550k | 631k | 592k | level | -0% | - | - | - |
| extraction calls in 100 turns | 101 | 100 | 100 | 100 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 403k | 490k | 603k | 716k | 751k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 861k | 1110k | 1153k | 1348k | 1343k | level | -0% | - | - | - |
| the conversation's tokens in 100 turns | 21.5M | 24.1M | 23.7M | 23.7M | 23.7M | level | 0% | 19.2M | 27.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 0 | 12 | a line |
| daemon resident, MB | 147 | 192 | 217 | 251 | 267 | faster than a line | 3% | - | - | - |
| daemon descriptors | 57 | 123 | 156 | 155 | 206 | slows | 5% | - | - | - |
| daemon threads | 17 | 19 | 19 | 20 | 22 | level | 5% | - | - | - |
| daemon CPU in 100 turns, s | 13.1 | 16.3 | 17.3 | 21.6 | 23 | a line | 2% | - | - | - |
| harness resident, MB | 927 | 939 | 828 | 831 | 924 | grows late | 5% | 758 | 842 | level |
| harness descriptors | 67 | 65 | 50 | 51 | 50 | level | 0 | 42 | 26 | level |
| harness threads | 88 | 86 | 76 | 78 | 77 | level | 0 | 83 | 73 | level |
| harness CPU in 100 turns, s | 44.4 | 65 | 110 | 169.2 | 201.7 | a line | 0% | 29.2 | 189.8 | a line |
| memory store, bytes | 4485k | 19.7M | 38.7M | 57.6M | 76.8M | a line | -0% | - | - | - |
| memory store's log, bytes | 4367k | 4594k | 4594k | 4647k | 4647k | level | -0% | - | - | - |
| kernel store, bytes | 1487k | 4063k | 7197k | 10.4M | 13.7M | a line | -0% | - | - | - |
| kernel store's log, bytes | 4413k | 4413k | 4742k | 4742k | 4742k | level | 2% | - | - | - |
| daemon's log, bytes | 384k | 1935k | 3871k | 5812k | 7750k | a line | -0% | - | - | - |
| plugin's log, bytes | 809k | 4033k | 8068k | 12.1M | 16.1M | a line | 0% | - | - | - |
| harness's session store, bytes | 12.3M | 42.8M | 80.5M | 119.1M | 158.1M | a line | -0% | 13.7M | 191.6M | a line |
| other files of the product, bytes | 294.0M | 294.6M | 294.6M | 294.0M | 294.7M | level | -0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 2 | 18 | 18 | 18 | 18 | level | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 20 | 19 | 19 | level | 0 | 4 | 1 | falls |
| rules gone from the request | 0 | 0 | 20 | 41 | 61 | a line | 0 | 0 | 79 | a line |
| opening the session again, ms | 2996 | 2998 | 2998 | 3010 | 3001 | level | - | 2889 | 2889 | grows late |
| first turn behind the opening, ms | 1252.3 | 1406.4 | 1676.2 | 1972.3 | 2202.9 | a line | - | 1011.1 | 1767 | a line |
