
| Pi | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 349k | 383k | 370k | 373k | 377k | level | 0 | 298k | 356k | level |
| request, bytes (largest) | 458k | 475k | 459k | 470k | 474k | level | 0 | 624k | 643k | level |
| system text, bytes | 3646 | 3646 | 3646 | 3646 | 3646 | level | 0 | 2781 | 2781 | level |
| tool descriptions, bytes | 13816 | 13816 | 13816 | 13816 | 13816 | level | 0 | 3121 | 3121 | level |
| m0 (history and memory block), bytes | 14761 | 45601 | 60705 | 62392 | 62946 | level | 0 | - | - | - |
| memory block, bytes | 628 | 2526 | 5237 | 7658 | 8454 | a line | 0 | - | - | - |
| history, bytes | 14242 | 43464 | 56145 | 55543 | 55322 | level | 0 | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 3215k | 3567k | 2850k | 3117k | 3023k | level | 0 | 1135k | 1235k | level |
| turn, ms (median) | 126.4 | 137.3 | 173 | 185 | 203.5 | level | -2% | 31.8 | 46.2 | level |
| turn, ms (95th) | 236.7 | 275.6 | 340.1 | 341.3 | 368.5 | falls | 1% | 79.1 | 98.2 | level |
| turn, ms (longest) | 478.2 | 328.7 | 1460.1 | 1196.1 | 435.9 | falls | -12% | 125.8 | 183.2 | grows late |
| typed text to request, ms (median) | 57.4 | 65.6 | 78.2 | 84 | 92.1 | level | 0% | 11.9 | 18.1 | a line |
| answer to next request, ms (median) | 53 | 62.9 | 74.8 | 77.5 | 86.6 | level | 1% | 17 | 22.1 | level |
| answer to next request, ms (95th) | 70.8 | 95.9 | 126.3 | 100.4 | 113.2 | level | -10% | 23.8 | 32.1 | falls |
| harness work in 100 turns, s | 11.7 | 13.7 | 19.6 | 18 | 19.2 | level | -1% | 3.2 | 4.5 | level |
| daemon pass, ms (median) | 16.2 | 24.2 | 31.8 | 36.3 | 42 | a line | -1% | - | - | - |
| daemon pass, ms (95th) | 23.2 | 32.6 | 66.8 | 50.9 | 59 | falls | -1% | - | - | - |
| daemon pass, ms (longest) | 229.9 | 39.4 | 1022.6 | 63.8 | 69.8 | falls | 1% | - | - | - |
| summary calls so far | 14 | 83 | 171 | 250 | 338 | a line | 0 | - | - | - |
| summary calls in 100 turns | 14 | 18 | 14 | 14 | 16 | level | 0 | - | - | - |
| summary tokens in 100 turns | 435k | 572k | 443k | 433k | 479k | level | 1% | - | - | - |
| extraction calls in 100 turns | 104 | 100 | 100 | 101 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 396k | 473k | 586k | 706k | 734k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 831k | 1045k | 1029k | 1139k | 1214k | level | 0% | - | - | - |
| the conversation's tokens in 100 turns | 19.2M | 22.8M | 21.9M | 22.0M | 22.5M | level | 0 | 18.6M | 22.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 2 | 70 | a line |
| daemon resident, MB | 157 | 201 | 244 | 242 | 259 | level | 3% | - | - | - |
| daemon descriptors | 56 | 93 | 126 | 157 | 181 | a line | 4% | - | - | - |
| daemon threads | 18 | 18 | 21 | 17 | 17 | level | 0 | - | - | - |
| daemon CPU in 100 turns, s | 11 | 14.5 | 15.8 | 18.8 | 20.9 | a line | 1% | - | - | - |
| harness resident, MB | 350 | 362 | 367 | 388 | 418 | level | 2% | 192 | 296 | level |
| harness descriptors | 33 | 33 | 33 | 33 | 33 | level | 0 | 21 | 21 | level |
| harness threads | 12 | 12 | 12 | 12 | 12 | level | 0 | 11 | 11 | level |
| harness CPU in 100 turns, s | 16.7 | 11.1 | 12.5 | 14.8 | 12.6 | level | 7% | 4.3 | 5.7 | a line |
| memory store, bytes | 4129k | 16.5M | 32.1M | 47.8M | 63.3M | a line | -0% | - | - | - |
| memory store's log, bytes | 4363k | 4532k | 4816k | 4816k | 4915k | level | -1% | - | - | - |
| kernel store, bytes | 1688k | 4346k | 7635k | 11.3M | 14.8M | a line | 1% | - | - | - |
| kernel store's log, bytes | 4281k | 4528k | 4652k | 4652k | 4652k | level | 2% | - | - | - |
| daemon's log, bytes | 385k | 1935k | 3876k | 5813k | 7755k | a line | 0% | - | - | - |
| plugin's log, bytes | 568k | 2832k | 5672k | 8507k | 11.3M | a line | 0% | - | - | - |
| harness's session store, bytes | 1427k | 7914k | 16.8M | 25.8M | 35.2M | a line | -0% | 1257k | 24.8M | a line |
| other files of the product, bytes | 221.9M | 221.9M | 221.9M | 221.9M | 221.9M | level | -0% | - | - | - |
| messages that wait for extraction | 0 | 0 | 0 | 0 | 0 | level | 0 | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 3 | 18 | 39 | 58 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 2 | 2 | faster than a line |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 2 | 78 | a line |
