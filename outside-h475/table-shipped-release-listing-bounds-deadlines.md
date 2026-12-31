### Past the limit, and a place refilled

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 200 | listed to the end, 32 a Find | 6 | 0 | 0 of 286 | 0 | 2.8 | 85174 | 0 | 2.2 | 2.3 |
| 200 | every third result gone at the host's check, asked again | 6 | 0 | 0 of 134 | 0 | 2.0 | 70476 | 0 | 1.3 | 1.4 |
| 1024 | listed to the end, 32 a Find | 6 | 0 | 0 of 1253 | 0 | 8.0 | 1283423 | 0 | 24.2 | 42.0 |
| 1024 | every third result gone at the host's check, asked again | 6 | 0 | 0 of 168 | 0 | 2.0 | 383684 | 0 | 6.7 | 6.8 |

### One Find at the bounds of one request (deadline 5,000 ms)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1024 of 4,084 bytes | 5 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286329 | 0 | 13.9 | 24.4 |
| 1024 of 4,084 bytes | 39 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286567 | 0 | 20.7 | 21.0 |
| 1024 of 4,084 bytes | 40 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4286574 | 0 | 22.1 | 22.3 |
| 1024 of 4,084 bytes | 343 words | 5 | 0 | 0 of 160 | 0 | 1.0 | 4288695 | 0 | 25.1 | 25.3 |
| 1024 of 4,084 bytes | 1,365 terms of two characters | 5 | 0 | 0 of 160 | 0 | 1.0 | 4290389 | 0 | 28.4 | 30.7 |

- 1024 candidates of 4,096 bytes of U+0001, a line of 25234544 bytes: `{"refusal":"malformed_request"}` in 31.7 ms
- 683 candidates of 4,096 bytes of U+0001, a line of 16831257 bytes: `{"refusal":"malformed_request"}` in 10.8 ms
- 682 candidates of 4,096 bytes of U+0001, a line of 16806614 bytes: `{"refusal":"malformed_request"}` in 10.8 ms
- 600 candidates of 4,096 bytes of U+0001, a line of 14785888 bytes: `{"request_id":"f-line","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"host_records"}]}` in 70.9 ms

### Under a short deadline (1,024 candidates, limit 32, deadlines of 1 to 40 ms)

| records | sources | reports | form of the results | Finds | deadlines, ms |
| --- | --- | --- | --- | --- | --- |
| 1024 | host_records | complete | the whole list | 336 | 2 to 40 |
| 1024 | host_records | unavailable | no result | 24 | 1 to 1 |
| 1024 | memory, host_records | complete, complete | the one list | 316 | 2 to 40 |
| 1024 | memory, host_records | partial deadline, complete | the candidates of the one list, the memories' places empty | 12 | 2 to 2 |
| 1024 | memory, host_records | unavailable, complete | the candidates' own best, no memory ranked | 8 | 2 to 2 |
| 1024 | memory, host_records | unavailable, unavailable | no result | 24 | 1 to 1 |
| 1024 of 4,084 bytes | host_records | complete | the whole list | 253 | 5 to 40 |
| 1024 of 4,084 bytes | host_records | unavailable | no result | 107 | 1 to 12 |
| 1024 of 4,084 bytes | memory, host_records | complete, complete | the one list | 238 | 5 to 40 |
| 1024 of 4,084 bytes | memory, host_records | partial deadline, complete | the candidates of the one list, the memories' places empty | 3 | 5 to 6 |
| 1024 of 4,084 bytes | memory, host_records | unavailable, complete | the candidates' own best, no memory ranked | 14 | 5 to 6 |
| 1024 of 4,084 bytes | memory, host_records | unavailable, unavailable | no result | 105 | 1 to 8 |
