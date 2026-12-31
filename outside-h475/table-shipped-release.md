
### One Find against a tournament of small batches (limit 32; 48 memories in the binding, 96 hidden from it)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 300 | one Find against the document's order | 48 | 0 | 0 of 1344 | 0 | 1.0 | 56516 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find | 48 | 0 | 0 of 1344 | 0 | 4.0 | 68797 | 0 | 1.4 | 1.6 |
| 300 | one Find against the document's order, beside memory | 48 | 0 | 0 of 1357 | 194 | 1.0 | 56525 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, beside memory | 48 | 0 | 0 of 1357 | 194 | 4.0 | 68806 | 0 | 2.2 | 3.2 |
| 300 | control: the same Find for the second principal against the first one, beside memory | 48 | 46 | 248 of 1357 | 395 | 1.0 | 56525 | 0 | 0.0 | 0.0 |
| 300 | one Find under version 2 against the one under version 1, beside memory | 48 | 0 | 0 of 1357 | 194 | 1.0 | 56525 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, under version 2, beside memory | 48 | 0 | 0 of 1357 | 194 | 4.0 | 68806 | 0 | 2.3 | 3.3 |
| 1000 | one Find against the document's order | 48 | 0 | 0 of 1475 | 0 | 1.0 | 184871 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find | 48 | 0 | 0 of 1475 | 0 | 13.7 | 245681 | 0 | 4.9 | 6.0 |
| 1000 | one Find against the document's order, beside memory | 48 | 0 | 0 of 1477 | 124 | 1.0 | 184880 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, beside memory | 48 | 0 | 0 of 1477 | 124 | 13.7 | 245690 | 0 | 5.9 | 7.1 |
| 1000 | control: the same Find for the second principal against the first one, beside memory | 48 | 39 | 155 of 1477 | 265 | 1.0 | 184880 | 0 | 0.0 | 0.0 |
| 1000 | one Find under version 2 against the one under version 1, beside memory | 48 | 0 | 0 of 1477 | 124 | 1.0 | 184880 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, under version 2, beside memory | 48 | 0 | 0 of 1477 | 124 | 13.7 | 245690 | 0 | 6.0 | 7.4 |

### A permitted set above one request (limit 32; 48 memories in the binding, 96 hidden from it)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1024 | one Find of the whole set | 12 | 0 | 0 of 357 | 0 | 1.0 | 190084 | 0 | 3.0 | 5.2 |
| 1024 | one Find of the whole set beside memory | 12 | 0 | 0 of 357 | 12 | 1.0 | 190093 | 0 | 4.1 | 5.3 |
| 1024 | one Find of the last 1,024 | 12 | 0 | 0 of 357 | 0 | 1.0 | 190084 | 0 | 3.1 | 3.4 |
| 1024 | tournament, first run | 12 | 0 | 0 of 357 | 0 | 1.0 | 190084 | 0 | 3.0 | 3.1 |
| 1024 | tournament, second run | 12 | 0 | 0 of 357 | 0 | 1.0 | 190084 | 0 | 3.0 | 3.1 |
| 1024 | tournament beside memory | 12 | 0 | 0 of 357 | 12 | 1.0 | 190093 | 0 | 3.9 | 4.2 |
| 1024 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 357 | 0 | 1.0 | 33165 | 0 | 0.6 | 1.5 |
| 2000 | one Find of the last 1,024 | 12 | 12 | 185 of 384 | 0 | 1.0 | 188945 | 0 | 3.1 | 3.2 |
| 2000 | tournament, first run | 12 | 0 | 0 of 384 | 0 | 3.0 | 381543 | 0 | 6.6 | 6.7 |
| 2000 | tournament, second run | 12 | 0 | 0 of 384 | 0 | 3.0 | 381543 | 0 | 6.5 | 6.7 |
| 2000 | tournament beside memory | 12 | 0 | 0 of 384 | 15 | 3.0 | 381552 | 0 | 7.5 | 8.1 |
| 2000 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 1.0 | 68020 | 0 | 1.2 | 3.1 |
| 2000 | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 3.0 | 381543 | 0 | 5.7 | 8.0 |
| 10000 | one Find of the last 1,024 | 12 | 12 | 339 of 384 | 0 | 1.0 | 190987 | 0 | 3.2 | 4.7 |
| 10000 | tournament, first run | 12 | 0 | 0 of 384 | 0 | 11.0 | 1935316 | 0 | 32.9 | 34.0 |
| 10000 | tournament, second run | 12 | 0 | 0 of 384 | 0 | 11.0 | 1935316 | 0 | 32.8 | 33.4 |
| 10000 | tournament beside memory | 12 | 0 | 0 of 384 | 6 | 11.0 | 1935325 | 0 | 33.5 | 34.4 |
| 10000 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 3.6 | 506104 | 0 | 9.0 | 28.4 |
| 10000 | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 11.0 | 1935315 | 0 | 10.2 | 13.2 |
| 50000 | one Find of the last 1,024 | 12 | 12 | 382 of 384 | 0 | 1.0 | 189260 | 0 | 3.8 | 4.8 |
| 50000 | tournament, first run | 12 | 0 | 0 of 384 | 0 | 52.0 | 9709314 | 0 | 165.1 | 167.7 |
| 50000 | tournament, second run | 12 | 0 | 0 of 384 | 0 | 52.0 | 9709314 | 0 | 165.0 | 169.8 |
| 50000 | tournament beside memory | 12 | 0 | 0 of 384 | 9 | 52.0 | 9709323 | 0 | 166.0 | 169.5 |
| 50000 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 9.3 | 1781100 | 0 | 31.0 | 65.4 |
| 50000 | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 52.0 | 9709272 | 0 | 34.8 | 39.4 |
| 250000 | one Find of the last 1,024 | 12 | 12 | 381 of 384 | 0 | 1.0 | 191347 | 0 | 6.3 | 13.0 |
| 250000 | tournament, first run | 12 | 0 | 0 of 384 | 0 | 254.0 | 48760089 | 0 | 848.5 | 873.4 |
| 250000 | tournament, second run | 12 | 0 | 0 of 384 | 0 | 254.0 | 48760089 | 0 | 852.1 | 873.9 |
| 250000 | tournament beside memory | 12 | 0 | 0 of 384 | 10 | 254.0 | 48760098 | 0 | 849.8 | 876.5 |
| 250000 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 79.6 | 16653676 | 0 | 276.8 | 790.0 |
| 250000 | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 254.0 | 48759865 | 0 | 147.4 | 151.6 |
| 1000000 | one Find of the last 1,024 | 12 | 12 | 384 of 384 | 0 | 1.0 | 192346 | 0 | 17.0 | 45.2 |
| 1000000 | tournament, first run | 12 | 0 | 0 of 384 | 0 | 1009.0 | 195196507 | 0 | 3498.3 | 3580.3 |
| 1000000 | tournament, second run | 12 | 0 | 0 of 384 | 0 | 1009.0 | 195196507 | 0 | 3498.1 | 3593.0 |
| 1000000 | tournament beside memory | 12 | 0 | 0 of 384 | 3 | 1009.0 | 195196516 | 0 | 3504.3 | 3601.2 |
| 1000000 | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 253.8 | 54758100 | 0 | 1348.1 | 1905.0 |
| 1000000 | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 1009.0 | 195195728 | 0 | 607.7 | 615.5 |
| 1024 of 4,084 bytes | one Find of the whole set | 12 | 0 | 0 of 384 | 0 | 1.0 | 4286345 | 0 | 13.7 | 25.7 |
| 1024 of 4,084 bytes | one Find of the whole set beside memory | 12 | 0 | 0 of 384 | 1 | 1.0 | 4286354 | 0 | 14.3 | 15.4 |
| 1024 of 4,084 bytes | one Find of the last 1,024 | 12 | 0 | 0 of 384 | 0 | 1.0 | 4286345 | 0 | 13.7 | 14.5 |
| 1024 of 4,084 bytes | tournament, first run | 12 | 0 | 0 of 384 | 0 | 1.0 | 4286345 | 0 | 13.6 | 14.3 |
| 1024 of 4,084 bytes | tournament, second run | 12 | 0 | 0 of 384 | 0 | 1.0 | 4286345 | 0 | 13.7 | 14.4 |
| 1024 of 4,084 bytes | tournament beside memory | 12 | 0 | 0 of 384 | 1 | 1.0 | 4286354 | 0 | 14.3 | 15.1 |
| 1024 of 4,084 bytes | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 1.0 | 4262627 | 0 | 14.4 | 15.8 |
| 20000 of 4,084 bytes | one Find of the last 1,024 | 12 | 12 | 380 of 384 | 0 | 1.0 | 4288494 | 0 | 15.7 | 22.6 |
| 20000 of 4,084 bytes | tournament, first run | 12 | 0 | 0 of 384 | 0 | 21.0 | 86428222 | 0 | 283.8 | 310.9 |
| 20000 of 4,084 bytes | tournament, second run | 12 | 0 | 0 of 384 | 0 | 21.0 | 86428222 | 0 | 295.0 | 313.6 |
| 20000 of 4,084 bytes | tournament beside memory | 12 | 0 | 0 of 384 | 2 | 21.0 | 86428231 | 0 | 288.0 | 302.7 |
| 20000 of 4,084 bytes | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 20.0 | 82056587 | 0 | 307.4 | 353.1 |
| 20000 of 4,084 bytes | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 21.0 | 86428211 | 0 | 70.0 | 106.8 |
| 100000 of 4,084 bytes | one Find of the last 1,024 | 12 | 12 | 370 of 384 | 0 | 1.0 | 4288472 | 0 | 25.0 | 26.1 |
| 100000 of 4,084 bytes | tournament, first run | 12 | 0 | 0 of 384 | 0 | 103.0 | 432454492 | 0 | 1432.9 | 1594.5 |
| 100000 of 4,084 bytes | tournament, second run | 12 | 0 | 0 of 384 | 0 | 103.0 | 432454492 | 0 | 1450.1 | 1589.0 |
| 100000 of 4,084 bytes | tournament beside memory | 12 | 0 | 0 of 384 | 4 | 103.0 | 432454501 | 0 | 1448.2 | 1563.5 |
| 100000 of 4,084 bytes | tournament of the records that hold a word of the query | 12 | 0 | 0 of 384 | 0 | 93.4 | 391467433 | 0 | 1576.1 | 1706.8 |
| 100000 of 4,084 bytes | tournament over 8 gateways at once | 12 | 0 | 0 of 384 | 0 | 103.0 | 432454419 | 0 | 254.6 | 271.8 |
