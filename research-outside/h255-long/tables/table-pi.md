
| Pi | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 349k | 383k | 382k | 382k | 398k | level | 0 | 298k | 356k | level |
| request, bytes (largest) | 458k | 475k | 462k | 466k | 486k | level | 0 | 624k | 643k | level |
| system text, bytes | 3646 | 3646 | 3646 | 3646 | 3646 | level | 0 | 2781 | 2781 | level |
| tool descriptions, bytes | 13816 | 13816 | 13816 | 13816 | 13816 | level | 0 | 3121 | 3121 | level |
| m0 (history and memory block), bytes | 14761 | 45601 | 56805 | 57344 | 57105 | level | 0 | - | - | - |
| memory block, bytes | 628 | 2526 | 2545 | 2545 | 2567 | level | 0 | - | - | - |
| history, bytes | 14242 | 43464 | 54925 | 55535 | 55322 | level | 0 | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 3215k | 3567k | 2946k | 3346k | 3799k | grows late | 0 | 1135k | 1235k | level |
| turn, ms (median) | 126.3 | 149.7 | 169.9 | 216.3 | 189.7 | level | 0% | 31.8 | 46.2 | level |
| turn, ms (95th) | 248.9 | 286 | 309.7 | 968.8 | 362.8 | level | 0% | 79.1 | 98.2 | level |
| turn, ms (longest) | 384.1 | 537.2 | 848.6 | 2200.7 | 385.1 | falls | 10% | 125.8 | 183.2 | grows late |
| typed text to request, ms (median) | 57.2 | 66.1 | 74.6 | 86.7 | 89.5 | a line | 3% | 11.9 | 18.1 | a line |
| answer to next request, ms (median) | 51.9 | 62.1 | 72.2 | 85.9 | 86.3 | a line | 1% | 17 | 22.1 | level |
| answer to next request, ms (95th) | 67.5 | 106.4 | 91.7 | 152 | 102.1 | faster than a line | 14% | 23.8 | 32.1 | falls |
| harness work in 100 turns, s | 11.6 | 14.3 | 16.3 | 25.5 | 18.7 | a line | 3% | 3.2 | 4.5 | level |
| daemon pass, ms (median) | 16 | 24.8 | 29 | 37.1 | 39 | a line | 0 | - | - | - |
| daemon pass, ms (95th) | 23.6 | 42.8 | 40.9 | 109.6 | 52.9 | a line | 3% | - | - | - |
| daemon pass, ms (longest) | 215.8 | 96.5 | 631.6 | 981.9 | 87.8 | falls | -7% | - | - | - |
| summary calls so far | 14 | 83 | 171 | 250 | 338 | a line | 0 | - | - | - |
| summary calls in 100 turns | 14 | 18 | 16 | 15 | 18 | level | 0 | - | - | - |
| summary tokens in 100 turns | 432k | 569k | 504k | 465k | 542k | level | -0% | - | - | - |
| extraction calls in 100 turns | 100 | 100 | 100 | 101 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 383k | 473k | 586k | 706k | 734k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 815k | 1042k | 1091k | 1171k | 1276k | faster than a line | -0% | - | - | - |
| the conversation's tokens in 100 turns | 19.2M | 22.7M | 22.7M | 22.6M | 23.3M | level | 0 | 18.6M | 22.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 2 | 70 | a line |
| daemon resident, MB | 160 | 205 | 233 | 265 | 287 | faster than a line | 6% | - | - | - |
| daemon descriptors | 57 | 93 | 159 | 169 | 194 | slows | -4% | - | - | - |
| daemon threads | 19 | 19 | 21 | 20 | 20 | level | 15% | - | - | - |
| daemon CPU in 100 turns, s | 11.1 | 14.9 | 16 | 19 | 21.3 | a line | 2% | - | - | - |
| harness resident, MB | 313 | 348 | 384 | 415 | 415 | level | 13% | 192 | 296 | level |
| harness descriptors | 33 | 33 | 33 | 33 | 33 | level | 0 | 21 | 21 | level |
| harness threads | 12 | 12 | 12 | 12 | 12 | level | 0 | 11 | 11 | level |
| harness CPU in 100 turns, s | 12 | 10.5 | 12.7 | 15.5 | 13.9 | level | -8% | 4.3 | 5.7 | a line |
| memory store, bytes | 4542k | 19.9M | 38.9M | 57.8M | 77.0M | a line | 0% | - | - | - |
| memory store's log, bytes | 4371k | 4511k | 4627k | 4627k | 4652k | level | 0% | - | - | - |
| kernel store, bytes | 1683k | 4370k | 7475k | 10.9M | 14.3M | a line | -0% | - | - | - |
| kernel store's log, bytes | 4310k | 4466k | 4557k | 4656k | 4705k | level | 0% | - | - | - |
| daemon's log, bytes | 386k | 1936k | 3876k | 5812k | 7753k | a line | 0% | - | - | - |
| plugin's log, bytes | 568k | 2832k | 5669k | 8508k | 11.3M | a line | 0% | - | - | - |
| harness's session store, bytes | 1426k | 7913k | 16.9M | 25.8M | 35.4M | a line | 0% | 1257k | 24.8M | a line |
| other files of the product, bytes | 221.9M | 221.9M | 221.9M | 221.9M | 221.9M | level | 0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 3 | 18 | 18 | 18 | 18 | level | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 20 | 20 | 19 | level | 0 | 2 | 2 | faster than a line |
| rules gone from the request | 0 | 0 | 20 | 40 | 61 | a line | 0 | 2 | 78 | a line |
| opening the session again, ms | 423 | 458 | 516 | 581 | 610 | a line | - | 248 | 327 | level |
| first turn behind the opening, ms | 495.1 | 693.1 | 993.9 | 1287.8 | 1535.4 | a line | - | 167.7 | 125.1 | level |
