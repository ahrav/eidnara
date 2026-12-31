
### One Find at the bounds of one request (deadline 5,000 ms)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1024 of 4,084 bytes | 5 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286329 | 0 | 13.5 | 39.4 |
| 1024 of 4,084 bytes | 39 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286567 | 0 | 20.6 | 20.7 |
| 1024 of 4,084 bytes | 40 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286574 | 0 | 22.5 | 24.6 |
| 1024 of 4,084 bytes | 343 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4288695 | 0 | 25.4 | 25.9 |
| 1024 of 4,084 bytes | 1,365 terms of two characters | 5 | 0 | 0 of 160 | 0 | 1.0 | 4290389 | 0 | 28.7 | 30.7 |

- 1024 candidates of 4,096 bytes of U+0001, a line of 25234544 bytes: `{"refusal":"malformed_request"}` in 33.1 ms
- 683 candidates of 4,096 bytes of U+0001, a line of 16831257 bytes: `{"refusal":"malformed_request"}` in 10.9 ms
- 682 candidates of 4,096 bytes of U+0001, a line of 16806614 bytes: `{"refusal":"malformed_request"}` in 11.3 ms
- 600 candidates of 4,096 bytes of U+0001, a line of 14785888 bytes: `{"request_id":"f-line","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"host_records"}]}` in 75.0 ms

### Past the limit, and a place refilled

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 200 | listed to the end, 32 a Find | 6 | 0 | 0 of 286 | 0 | 2.8 | 85174 | 0 | 2.0 | 2.5 |
| 200 | every third result gone at the host's check, asked again | 6 | 0 | 0 of 134 | 0 | 2.0 | 70476 | 0 | 1.3 | 1.3 |
| 1024 | listed to the end, 32 a Find | 6 | 0 | 0 of 1253 | 0 | 8.0 | 1283423 | 0 | 23.1 | 40.5 |
| 1024 | every third result gone at the host's check, asked again | 6 | 0 | 0 of 168 | 0 | 2.0 | 383684 | 0 | 6.5 | 6.7 |

### A permitted set above one request (limit 32; 48 memories in the binding, 96 hidden from it)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 600 | one Find of the whole set | 6 | 0 | 0 of 192 | 0 | 1.0 | 110920 | 0 | 1.9 | 2.9 |
| 600 | one Find of the whole set beside memory | 6 | 0 | 0 of 192 | 29 | 1.0 | 110929 | 0 | 2.8 | 3.7 |
| 600 | one Find of the last 1,024 | 6 | 0 | 0 of 192 | 0 | 1.0 | 110920 | 0 | 1.9 | 2.0 |
| 600 | tournament, first run | 6 | 0 | 0 of 192 | 0 | 1.0 | 110920 | 0 | 1.8 | 1.9 |
| 600 | tournament, second run | 6 | 0 | 0 of 192 | 0 | 1.0 | 110920 | 0 | 1.8 | 1.8 |
| 600 | tournament beside memory | 6 | 0 | 0 of 192 | 29 | 1.0 | 110929 | 0 | 2.9 | 3.0 |
| 600 | tournament of the records that hold a word of the query | 6 | 0 | 0 of 192 | 0 | 1.0 | 26720 | 0 | 0.7 | 0.9 |
| 3000 | one Find of the last 1,024 | 6 | 6 | 131 of 192 | 0 | 1.0 | 188706 | 0 | 3.1 | 3.9 |
| 3000 | tournament, first run | 6 | 0 | 0 of 192 | 0 | 4.0 | 573678 | 0 | 10.0 | 10.1 |
| 3000 | tournament, second run | 6 | 0 | 0 of 192 | 0 | 4.0 | 573678 | 0 | 10.0 | 10.0 |
| 3000 | tournament beside memory | 6 | 0 | 0 of 192 | 6 | 4.0 | 573687 | 0 | 11.0 | 11.2 |
| 3000 | tournament of the records that hold a word of the query | 6 | 0 | 0 of 192 | 0 | 1.0 | 63891 | 0 | 1.4 | 2.4 |
| 3000 | tournament over 8 gateways at once | 6 | 0 | 0 of 192 | 0 | 4.0 | 573678 | 0 | 5.9 | 8.7 |
| 1500 of 4,084 bytes | one Find of the last 1,024 | 6 | 6 | 65 of 192 | 0 | 1.0 | 4286946 | 0 | 14.1 | 32.8 |
| 1500 of 4,084 bytes | tournament, first run | 6 | 0 | 0 of 192 | 0 | 3.0 | 6547590 | 0 | 22.0 | 27.1 |
| 1500 of 4,084 bytes | tournament, second run | 6 | 0 | 0 of 192 | 0 | 3.0 | 6547590 | 0 | 21.7 | 25.6 |
| 1500 of 4,084 bytes | tournament beside memory | 6 | 0 | 0 of 192 | 2 | 3.0 | 6547599 | 0 | 22.5 | 23.0 |
| 1500 of 4,084 bytes | tournament of the records that hold a word of the query | 6 | 0 | 0 of 192 | 0 | 3.0 | 6491778 | 0 | 23.1 | 23.9 |
| 1500 of 4,084 bytes | tournament over 8 gateways at once | 6 | 0 | 0 of 192 | 0 | 3.0 | 6547590 | 0 | 21.3 | 36.9 |

### One Find against a tournament of small batches (limit 32; 48 memories in the binding, 96 hidden from it)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 300 | one Find against the document's order | 24 | 0 | 0 of 675 | 0 | 1.0 | 56515 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find | 24 | 0 | 0 of 675 | 0 | 4.0 | 69085 | 0 | 1.4 | 1.6 |
| 300 | one Find against the document's order, beside memory | 24 | 0 | 0 of 680 | 94 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, beside memory | 24 | 0 | 0 of 680 | 94 | 4.0 | 69094 | 0 | 2.3 | 2.9 |
| 300 | control: the same Find for the second principal against the first one, beside memory | 24 | 23 | 124 of 680 | 193 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | one Find under version 2 against the one under version 1, beside memory | 24 | 0 | 0 of 680 | 94 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, under version 2, beside memory | 24 | 0 | 0 of 680 | 94 | 4.0 | 69094 | 0 | 2.3 | 2.8 |
| 1000 | one Find against the document's order | 24 | 0 | 0 of 751 | 0 | 1.0 | 185149 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find | 24 | 0 | 0 of 751 | 0 | 14.3 | 255464 | 0 | 5.4 | 6.1 |
| 1000 | one Find against the document's order, beside memory | 24 | 0 | 0 of 752 | 53 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, beside memory | 24 | 0 | 0 of 752 | 53 | 14.3 | 255473 | 0 | 6.2 | 7.4 |
| 1000 | control: the same Find for the second principal against the first one, beside memory | 24 | 19 | 57 of 752 | 96 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | one Find under version 2 against the one under version 1, beside memory | 24 | 0 | 0 of 752 | 53 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, under version 2, beside memory | 24 | 0 | 0 of 752 | 53 | 14.3 | 255473 | 0 | 6.3 | 7.5 |
