
| Pi | turn 100 | turn 500 | turn 1000 | turn 1500 | turn 2000 | shape | second run at 2000 | without: turn 100 | turn 2000 | shape |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|
| request, bytes (median of 100 turns) | 310k | 345k | 358k | 328k | 355k | level | 0% | 298k | 356k | level |
| request, bytes (largest) | 576k | 567k | 560k | 515k | 543k | level | 0% | 624k | 643k | level |
| system text, bytes | 3646 | 3646 | 3646 | 3646 | 3646 | level | 0 | 2781 | 2781 | level |
| tool descriptions, bytes | 13816 | 13816 | 13816 | 13816 | 13816 | level | 0 | 3121 | 3121 | level |
| m0 (history and memory block), bytes | 15744 | 45694 | 60662 | 62530 | 62959 | level | 0% | - | - | - |
| memory block, bytes | 628 | 2672 | 5237 | 7803 | 8454 | a line | 0 | - | - | - |
| history, bytes | 15233 | 43425 | 56102 | 55532 | 55400 | level | -0% | - | - | - |
| requests in 100 turns | 210 | 210 | 210 | 211 | 210 | level | 0 | 210 | 210 | level |
| bytes sent in 100 turns that no cache holds | 1959k | 1942k | 1884k | 1884k | 1831k | level | 0% | 1135k | 1235k | level |
| turn, ms (median) | 118.1 | 139.3 | 163 | 175.3 | 195.4 | level | -4% | 31.8 | 46.2 | level |
| turn, ms (95th) | 247.2 | 276.3 | 350.5 | 341.2 | 379.7 | level | -1% | 79.1 | 98.2 | level |
| turn, ms (longest) | 523.8 | 460.7 | 555.4 | 1195.7 | 451.5 | grows late | 4% | 125.8 | 183.2 | grows late |
| typed text to request, ms (median) | 53.2 | 65.6 | 79.7 | 81.9 | 90.9 | a line | 1% | 11.9 | 18.1 | a line |
| answer to next request, ms (median) | 55 | 62.7 | 74 | 76.8 | 87.6 | a line | -1% | 17 | 22.1 | level |
| answer to next request, ms (95th) | 73.2 | 81.4 | 137.4 | 97.5 | 117.5 | level | -2% | 23.8 | 32.1 | falls |
| harness work in 100 turns, s | 11.7 | 14 | 17.2 | 17.5 | 19.1 | level | 1% | 3.2 | 4.5 | level |
| daemon pass, ms (median) | 15.8 | 24.2 | 32.4 | 36.3 | 42.2 | a line | 0 | - | - | - |
| daemon pass, ms (95th) | 23.8 | 34.5 | 56.5 | 48.6 | 60.7 | grows late | -7% | - | - | - |
| daemon pass, ms (longest) | 185.5 | 371.4 | 194.6 | 68.1 | 71.2 | falls | -10% | - | - | - |
| summary calls so far | 15 | 85 | 170 | 249 | 340 | a line | -0% | - | - | - |
| summary calls in 100 turns | 15 | 19 | 16 | 14 | 19 | level | 0 | - | - | - |
| summary tokens in 100 turns | 468k | 599k | 500k | 424k | 601k | level | 0% | - | - | - |
| extraction calls in 100 turns | 100 | 102 | 100 | 101 | 100 | level | 0 | - | - | - |
| extraction tokens in 100 turns | 383k | 482k | 586k | 706k | 734k | a line | 0 | - | - | - |
| the product's tokens in 100 turns | 851k | 1081k | 1087k | 1130k | 1335k | faster than a line | 0% | - | - | - |
| the conversation's tokens in 100 turns | 19.4M | 21.1M | 21.4M | 20.7M | 21.5M | level | 0% | 18.6M | 22.0M | level |
| harness compactions so far | 0 | 0 | 0 | 0 | 0 | level | 0 | 2 | 70 | a line |
| daemon resident, MB | 166 | 204 | 257 | 251 | 274 | level | -1% | - | - | - |
| daemon descriptors | 57 | 94 | 136 | 169 | 191 | slows | -5% | - | - | - |
| daemon threads | 19 | 19 | 24 | 18 | 18 | falls | 0 | - | - | - |
| daemon CPU in 100 turns, s | 11.4 | 14.7 | 16.8 | 18.8 | 22.4 | a line | -0% | - | - | - |
| harness resident, MB | 617 | 645 | 457 | 391 | 404 | level | 2% | 192 | 296 | level |
| harness descriptors | 33 | 33 | 33 | 33 | 33 | level | 0 | 21 | 21 | level |
| harness threads | 12 | 12 | 12 | 12 | 12 | level | 0 | 11 | 11 | level |
| harness CPU in 100 turns, s | 15.6 | 10.8 | 11.1 | 13.7 | 13.2 | level | 4% | 4.3 | 5.7 | a line |
| memory store, bytes | 4276k | 16.7M | 32.1M | 47.6M | 63.3M | a line | -0% | - | - | - |
| memory store's log, bytes | 4310k | 5006k | 5006k | 5006k | 5006k | level | -2% | - | - | - |
| kernel store, bytes | 1683k | 4215k | 7414k | 11.1M | 14.5M | a line | 0% | - | - | - |
| kernel store's log, bytes | 4231k | 4281k | 4689k | 4689k | 4705k | level | -5% | - | - | - |
| daemon's log, bytes | 386k | 1931k | 3864k | 5797k | 7734k | a line | -0% | - | - | - |
| plugin's log, bytes | 567k | 2829k | 5670k | 8501k | 11.3M | a line | 0% | - | - | - |
| harness's session store, bytes | 1360k | 6959k | 14.2M | 21.9M | 29.6M | a line | 0% | 1257k | 24.8M | a line |
| other files of the product, bytes | 221.9M | 221.9M | 221.9M | 221.9M | 221.9M | level | -0% | - | - | - |
| notices to the person so far | 2 | 2 | 2 | 2 | 2 | level | 0 | - | - | - |
| rules stated | 4 | 20 | 40 | 60 | 80 | a line | 0 | 4 | 80 | a line |
| rules in the memory block | 3 | 19 | 39 | 59 | 64 | a line | 0 | - | - | - |
| rules anywhere in the request | 4 | 20 | 40 | 60 | 65 | a line | 0 | 2 | 2 | faster than a line |
| rules gone from the request | 0 | 0 | 0 | 0 | 15 | grows late | 0 | 2 | 78 | a line |
