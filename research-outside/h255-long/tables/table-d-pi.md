
| Pi | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 310k | 344k | 343k | 336k | 356k | level | -0% | 298k | 356k | level |
| request, bytes (largest) | 576k | 553k | 499k | 547k | 533k | level | 2% | 624k | 643k | level |
| system text, bytes | 3646 | 3646 | 3646 | 3646 | 3646 | level | 0 | 2781 | 2781 | level |
| tool descriptions, bytes | 13816 | 13816 | 13816 | 13816 | 13816 | level | 0 | 3121 | 3121 | level |
| m0 (history and memory block), bytes | 15744 | 46180 | 57965 | 63043 | 63362 | level | -1% | - | - | - |
| memory block, bytes | 628 | 2672 | 5092 | 7803 | 8454 | a line | 0 | - | - | - |
| history, bytes | 15233 | 43908 | 53567 | 56011 | 55655 | level | -0% | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 1959k | 1731k | 1847k | 2174k | 2020k | level | -9% | 1135k | 1235k | level |
| turn, ms (median) | 148.6 | 154.4 | 156.1 | 178.1 | 193.3 | a line | 1% | 31.8 | 46.2 | level |
| turn, ms (95th) | 536.5 | 324.2 | 292.8 | 349 | 349 | faster than a line | 8% | 79.1 | 98.2 | level |
| turn, ms (longest) | 1064 | 463.2 | 370.6 | 1215.7 | 395.4 | grows late | 16% | 125.8 | 183.2 | grows late |
| typed text to request, ms (median) | 63.6 | 67 | 72.8 | 81.9 | 87.8 | a line | 4% | 11.9 | 18.1 | a line |
| answer to next request, ms (median) | 66.8 | 63.8 | 69.9 | 77 | 83 | a line | 5% | 17 | 22.1 | level |
| answer to next request, ms (95th) | 135 | 108.8 | 83.1 | 96.3 | 120.6 | faster than a line | 1% | 23.8 | 32.1 | falls |
| harness work in 100 turns, s | 19 | 15 | 15.2 | 17.6 | 18.4 | a line | 5% | 3.2 | 4.5 | level |
| daemon pass, ms (median) | 22.5 | 24.9 | 30.4 | 36.5 | 40.9 | a line | 4% | - | - | - |
| daemon pass, ms (95th) | 165.8 | 54.2 | 39.1 | 49.8 | 53.9 | faster than a line | 4% | - | - | - |
| daemon pass, ms (longest) | 982.9 | 268.5 | 51.6 | 59.7 | 74.8 | grows late | -4% | - | - | - |
| summary calls so far | 15 | 83 | 164 | 252 | 336 | a line | 1% | - | - | - |
| summary calls in 100 turns | 15 | 17 | 13 | 16 | 15 | level | 27% | - | - | - |
| summary tokens in 100 turns | 464k | 533k | 417k | 502k | 467k | level | 28% | - | - | - |
| extraction calls in 100 turns | 103 | 100 | 100 | 101 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 393k | 473k | 586k | 706k | 734k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 857k | 1006k | 1003k | 1209k | 1202k | level | 11% | - | - | - |
| the conversation's tokens in 100 turns | 19.4M | 20.3M | 20.4M | 21.0M | 21.7M | level | -1% | 18.6M | 22.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 2 | 70 | a line |
| daemon resident, MB | 162 | 200 | 225 | 236 | 260 | faster than a line | 1% | - | - | - |
| daemon descriptors | 57 | 93 | 132 | 160 | 186 | a line | 5% | - | - | - |
| daemon threads | 19 | 19 | 19 | 17 | 17 | level | 0 | - | - | - |
| daemon CPU in 100 turns, s | 11.7 | 14.3 | 15.3 | 19.6 | 20.8 | a line | 9% | - | - | - |
| harness resident, MB | 672 | 674 | 343 | 398 | 368 | level | 14% | 192 | 296 | level |
| harness descriptors | 33 | 33 | 33 | 33 | 33 | level | 0 | 21 | 21 | level |
| harness threads | 12 | 12 | 12 | 12 | 12 | level | 0 | 11 | 11 | level |
| harness CPU in 100 turns, s | 16.4 | 10.5 | 12.2 | 14 | 12.6 | level | 6% | 4.3 | 5.7 | a line |
| memory store, bytes | 4080k | 14.9M | 28.8M | 42.7M | 56.6M | a line | -0% | - | - | - |
| memory store's log, bytes | 4392k | 4874k | 5006k | 5006k | 5109k | level | 2% | - | - | - |
| kernel store, bytes | 1712k | 4211k | 7504k | 11.0M | 14.5M | a line | 0% | - | - | - |
| kernel store's log, bytes | 4244k | 4487k | 4639k | 4787k | 4800k | level | -3% | - | - | - |
| daemon's log, bytes | 386k | 1930k | 3860k | 5798k | 7731k | a line | 0% | - | - | - |
| plugin's log, bytes | 568k | 2831k | 5662k | 8493k | 11.3M | a line | -0% | - | - | - |
| harness's session store, bytes | 1360k | 6903k | 14.3M | 21.8M | 29.6M | a line | 0% | 1257k | 24.8M | a line |
| other files of the product, bytes | 221.9M | 221.9M | 221.9M | 221.9M | 221.9M | level | 0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 3 | 19 | 38 | 59 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 2 | 2 | faster than a line |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 2 | 78 | a line |
