Runs: 10. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

| figure | fresh/keyed | fresh/eidnara | aged/keyed | aged/eidnara |
| --- | --- | --- | --- | --- |
| correctness | 3/4 | moves | 2/4 | moves |
| missed_evidence | 0/3 | 0/3 | 0/3 | 0/3 |
| unseen_inputs | 0 | 0 | 0 | 0 |
| stale_answers | 1/1 | moves | 2/2 | moves |
| duplicate_actions | 0 | 0 | 0 | 0 |
| lost | final_action 1 | moves | final_action 2 | moves |
| replaced_entered | capture 1 | moves | capture 2 | moves |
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

The figures that move, 21 of 82:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/keyed | latency.p50 | 88 | 90 | 95 | 7.8 | 9 of 9 | 5 |
| fresh/keyed | latency.p95 | 115 | 127 | 133 | 14.2 | 9 of 9 | 9 |
| fresh/eidnara | correctness | 3/4 | 3/4 | 4/4 |  | 5 of 9 | 2 |
| fresh/eidnara | stale_answers | 0/1 | 0/1 | 1/1 |  | 5 of 9 | 2 |
| fresh/eidnara | lost | final_action 1 | final_action 1 | none |  | 5 of 9 | 2 |
| fresh/eidnara | replaced_entered | capture 1 | capture 1 | none |  | 5 of 9 | 2 |
| fresh/eidnara | latency.p50 | 68 | 70.5 | 76 | 11.3 | 7 of 9 | 8 |
| fresh/eidnara | latency.p95 | 147 | 152.5 | 160 | 8.5 | 9 of 9 | 9 |
| fresh/eidnara | index_upkeep.processor_ms | 1130 | 1140 | 1260 | 11.4 | 8 of 9 | 6 |
| aged/keyed | latency.p50 | 91 | 94.5 | 101 | 10.6 | 9 of 9 | 9 |
| aged/keyed | latency.p95 | 118 | 127.5 | 145 | 21.2 | 9 of 9 | 9 |
| aged/eidnara | correctness | 3/4 | 3/4 | 4/4 |  | 4 of 9 | 2 |
| aged/eidnara | stale_answers | 0/2 | 1/2 | 1/2 |  | 4 of 9 | 2 |
| aged/eidnara | lost | final_action 1 | final_action 1 | none |  | 4 of 9 | 2 |
| aged/eidnara | replaced_entered | capture 1 | capture 1 | none |  | 4 of 9 | 2 |
| aged/eidnara | latency.p50 | 75 | 77.5 | 90 | 19.4 | 9 of 9 | 8 |
| aged/eidnara | latency.p95 | 148 | 151 | 200 | 34.4 | 8 of 9 | 6 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 | 1794048 | 0.5 | 4 of 9 | 3 |
| aged/eidnara | index_upkeep.store.wal | 4841064 | 4841064 | 5636224 | 16.4 | 4 of 9 | 4 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 6700648 | 6700648 | 7487616 | 11.7 | 4 of 9 | 4 |
| aged/eidnara | index_upkeep.processor_ms | 1270 | 1290 | 1340 | 5.4 | 8 of 9 | 6 |
