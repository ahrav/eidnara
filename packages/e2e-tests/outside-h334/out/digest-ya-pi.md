Runs: 10. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

| figure | fresh/none | fresh/keyed | fresh/eidnara | fresh/eidnara_off | aged/none | aged/keyed | aged/eidnara | aged/eidnara_off |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 | 2/4 | 4/4 | 4/4 | 2/4 |
| missed_evidence | 2/3 | 0/3 | 0/3 | 2/3 | 2/3 | 0/3 | 0/3 | 2/3 |
| unseen_inputs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 | 0/2 | 0/2 | 0/2 | 0/2 |
| duplicate_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lost | capture 2 | none | none | capture 2 | capture 2 | none | none | capture 2 |
| replaced_entered | none | none | none | none | none | none | none | none |
| latency.p50 | 6 | moves | moves | 23 | moves | moves | moves | moves |
| latency.p95 | moves | moves | moves | moves | moves | moves | moves | moves |
| latency.censored | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| calls.model_calls | 4 | 8 | 5 | 5 | 4 | 8 | 5 | 5 |
| calls.tool_calls | 0 | 4 | 1 | 1 | 0 | 4 | 1 | 1 |
| tokens.tokens_in | 10717 | 27262 | 34767 | 31687 | 10716 | 27612 | 35613 | 31686 |
| tokens.tokens_out | 335 | 947 | 334 | 336 | 335 | 947 | 334 | 336 |
| tokens.lower_bound | false | false | false | false | false | false | false | false |
| index_upkeep | none |  |  |  | none |  |  |  |
| upkeep_tokens.tokens_in |  | 0 | 20557 | 0 |  | 0 | 21161 | 0 |
| upkeep_tokens.tokens_out |  | 0 | 524 | 0 |  | 0 | 524 | 0 |
| index_upkeep.log.bytes |  | 1664 |  |  |  | 2421 |  |  |
| index_upkeep.store.file |  |  | 1683456 | 897024 |  |  | 1798144 | 1789952 |
| index_upkeep.store.wal |  |  | 5912264 | 3489704 |  |  | 7090584 | 4132424 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | 7661256 | 4452264 |  |  | 8954264 | 5987912 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 18 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p95 | 8 | 8 | 9 | 12.5 | 2 of 9 | 2 |
| fresh/keyed | latency.p50 | 11 | 11 | 12 | 9.1 | 3 of 9 | 2 |
| fresh/keyed | latency.p95 | 22 | 23 | 23 | 4.3 | 6 of 9 | 2 |
| fresh/eidnara | latency.p50 | 38 | 39 | 43 | 12.8 | 9 of 9 | 5 |
| fresh/eidnara | latency.p95 | 78 | 79 | 83 | 6.3 | 9 of 9 | 5 |
| fresh/eidnara | index_upkeep.processor_ms | 1280 | 1295 | 1310 | 2.3 | 6 of 9 | 4 |
| fresh/eidnara_off | latency.p95 | 53 | 56 | 56 | 5.4 | 4 of 9 | 3 |
| fresh/eidnara_off | index_upkeep.processor_ms | 1100 | 1110 | 1120 | 1.8 | 2 of 9 | 3 |
| aged/none | latency.p50 | 5 | 6 | 7 | 33.3 | 2 of 9 | 3 |
| aged/none | latency.p95 | 7 | 7 | 8 | 14.3 | 1 of 9 | 2 |
| aged/keyed | latency.p50 | 11 | 11 | 12 | 9.1 | 1 of 9 | 2 |
| aged/keyed | latency.p95 | 22 | 22 | 24 | 9.1 | 4 of 9 | 3 |
| aged/eidnara | latency.p50 | 39 | 40 | 40 | 2.5 | 6 of 9 | 2 |
| aged/eidnara | latency.p95 | 79 | 80 | 80 | 1.3 | 7 of 9 | 2 |
| aged/eidnara | index_upkeep.processor_ms | 1430 | 1440 | 1440 | 0.7 | 2 of 9 | 2 |
| aged/eidnara_off | latency.p50 | 23 | 23 | 27 | 17.4 | 1 of 9 | 2 |
| aged/eidnara_off | latency.p95 | 53 | 55 | 56 | 5.5 | 7 of 9 | 4 |
| aged/eidnara_off | index_upkeep.processor_ms | 1150 | 1155 | 1160 | 0.9 | 5 of 9 | 2 |
