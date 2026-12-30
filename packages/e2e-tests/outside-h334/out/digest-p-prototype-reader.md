Runs: 10. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

| figure | fresh/keyed | fresh/eidnara | aged/keyed | aged/eidnara |
| --- | --- | --- | --- | --- |
| correctness | 3/4 | 4/4 | 2/4 | 4/4 |
| missed_evidence | 0/3 | 0/3 | 0/3 | 0/3 |
| unseen_inputs | 0 | 0 | 0 | 0 |
| stale_answers | 1/1 | 0/1 | 2/2 | 0/2 |
| duplicate_actions | 0 | 0 | 0 | 0 |
| lost | final_action 1 | none | final_action 2 | none |
| replaced_entered | capture 1 | none | capture 2 | none |
| latency.p50 | moves | moves | moves | moves |
| latency.p95 | moves | moves | moves | moves |
| latency.censored | 0 | 0 | 0 | 0 |
| calls.model_calls | 8 | 5 | 8 | 5 |
| calls.tool_calls | 4 | 1 | 4 | 1 |
| tokens.tokens_in | 115522 | 89390 | 115868 | 89977 |
| tokens.tokens_out | 935 | 334 | 935 | 334 |
| tokens.lower_bound | false | false | false | false |
| upkeep_tokens.tokens_in | 0 | 21207 | 0 | 21812 |
| upkeep_tokens.tokens_out | 0 | 524 | 0 | 524 |
| index_upkeep.log.bytes | 1880 |  | 3076 |  |
| index_upkeep.store.file |  | 1683456 |  | moves |
| index_upkeep.store.wal |  | 5685664 |  | moves |
| index_upkeep.store.shm |  | 65536 |  | 65536 |
| index_upkeep.store (the bound's figure) |  | 7434656 |  | moves |
| index_upkeep.processor_ms |  | moves |  | moves |
| index_upkeep.product_calls |  | 4 |  | 4 |

The figures that move, 13 of 82:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/keyed | latency.p50 | 89 | 92.5 | 97 | 8.6 | 8 of 9 | 8 |
| fresh/keyed | latency.p95 | 116 | 123 | 133 | 13.8 | 9 of 9 | 5 |
| fresh/eidnara | latency.p50 | 67 | 71.5 | 77 | 14.0 | 9 of 9 | 6 |
| fresh/eidnara | latency.p95 | 146 | 150 | 178 | 21.3 | 9 of 9 | 8 |
| fresh/eidnara | index_upkeep.processor_ms | 1130 | 1145 | 1260 | 11.4 | 8 of 9 | 5 |
| aged/keyed | latency.p50 | 92 | 99 | 104 | 12.1 | 7 of 9 | 8 |
| aged/keyed | latency.p95 | 121 | 122.5 | 133 | 9.8 | 9 of 9 | 6 |
| aged/eidnara | latency.p50 | 73 | 78 | 94 | 26.9 | 8 of 9 | 7 |
| aged/eidnara | latency.p95 | 147 | 159.5 | 185 | 23.8 | 9 of 9 | 9 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 | 1794048 | 0.5 | 2 of 9 | 3 |
| aged/eidnara | index_upkeep.store.wal | 4841064 | 4841064 | 5636224 | 16.4 | 9 of 9 | 5 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 6700648 | 6700648 | 7487616 | 11.7 | 9 of 9 | 5 |
| aged/eidnara | index_upkeep.processor_ms | 1280 | 1290 | 1370 | 7.0 | 7 of 9 | 5 |
