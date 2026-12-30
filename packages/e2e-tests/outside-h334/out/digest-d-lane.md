Runs: 4. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

| figure | fresh/none | fresh/keyed | fresh/eidnara | fresh/eidnara_off | aged/none | aged/keyed | aged/eidnara | aged/eidnara_off |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| correctness | 2/4 | 4/4 | 4/4 | 2/4 | 2/4 | 4/4 | 4/4 | 2/4 |
| missed_evidence | 2/3 | 0/3 | 0/3 | 2/3 | 2/3 | 0/3 | 0/3 | 2/3 |
| unseen_inputs | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| stale_answers | 0/1 | 0/1 | 0/1 | 0/1 | 0/2 | 0/2 | 0/2 | 0/2 |
| duplicate_actions | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lost | capture 2 | none | none | capture 2 | capture 2 | none | none | capture 2 |
| replaced_entered | none | none | none | none | none | none | none | none |
| latency.p50 | moves | moves | moves | moves | moves | moves | moves | moves |
| latency.p95 | moves | moves | moves | moves | moves | moves | moves | moves |
| latency.censored | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| calls.model_calls | 4 | 8 | 5 | 5 | 4 | 8 | 5 | 5 |
| calls.tool_calls | 0 | 4 | 1 | 1 | 0 | 4 | 1 | 1 |
| tokens.tokens_in | 54853 | 115522 | 89390 | 87904 | 54849 | 115868 | 89977 | 87899 |
| tokens.tokens_out | 335 | 935 | 334 | 336 | 335 | 935 | 334 | 336 |
| tokens.lower_bound | false | false | false | false | false | false | false | false |
| index_upkeep | none |  |  |  | none |  |  |  |
| upkeep_tokens.tokens_in |  | 0 | 21207 | 0 |  | 0 | 21812 | 0 |
| upkeep_tokens.tokens_out |  | 0 | 524 | 0 |  | 0 | 524 | 0 |
| index_upkeep.log.bytes |  | 1880 |  |  |  | 3076 |  |  |
| index_upkeep.store.file |  |  | 1683456 | 897024 |  |  | moves | 1789952 |
| index_upkeep.store.wal |  |  | 5685664 | 3502064 |  |  | moves | 4206584 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | 7434656 | 4464624 |  |  | moves | 6062072 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 23 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 49 | 51 | 52 | 5.9 | 2 of 3 | 3 |
| fresh/none | latency.p95 | 62 | 64.5 | 67 | 7.8 | 3 of 3 | 4 |
| fresh/keyed | latency.p50 | 90 | 91 | 92 | 2.2 | 3 of 3 | 3 |
| fresh/keyed | latency.p95 | 115 | 129 | 132 | 13.2 | 3 of 3 | 3 |
| fresh/eidnara | latency.p50 | 72 | 73.5 | 78 | 8.2 | 3 of 3 | 4 |
| fresh/eidnara | latency.p95 | 145 | 160.5 | 191 | 28.7 | 3 of 3 | 4 |
| fresh/eidnara | index_upkeep.processor_ms | 1130 | 1140 | 1150 | 1.8 | 2 of 3 | 3 |
| fresh/eidnara_off | latency.p50 | 68 | 72.5 | 79 | 15.2 | 3 of 3 | 4 |
| fresh/eidnara_off | latency.p95 | 131 | 156.5 | 167 | 23.0 | 3 of 3 | 4 |
| fresh/eidnara_off | index_upkeep.processor_ms | 980 | 1000 | 1070 | 9.0 | 2 of 3 | 3 |
| aged/none | latency.p50 | 48 | 50 | 51 | 6.0 | 2 of 3 | 3 |
| aged/none | latency.p95 | 64 | 66 | 74 | 15.2 | 3 of 3 | 4 |
| aged/keyed | latency.p50 | 92 | 95 | 100 | 8.4 | 3 of 3 | 4 |
| aged/keyed | latency.p95 | 122 | 124 | 129 | 5.6 | 3 of 3 | 4 |
| aged/eidnara | latency.p50 | 76 | 80.5 | 86 | 12.4 | 3 of 3 | 4 |
| aged/eidnara | latency.p95 | 146 | 148.5 | 154 | 5.4 | 3 of 3 | 3 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 | 1794048 | 0.5 | 3 of 3 | 2 |
| aged/eidnara | index_upkeep.store.wal | 4841064 | 4927584 | 5636224 | 16.1 | 3 of 3 | 3 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 6700648 | 6787168 | 7487616 | 11.6 | 3 of 3 | 3 |
| aged/eidnara | index_upkeep.processor_ms | 1260 | 1280 | 1320 | 4.7 | 3 of 3 | 4 |
| aged/eidnara_off | latency.p50 | 68 | 68.5 | 72 | 5.8 | 3 of 3 | 3 |
| aged/eidnara_off | latency.p95 | 132 | 145 | 148 | 11.0 | 3 of 3 | 4 |
| aged/eidnara_off | index_upkeep.processor_ms | 1020 | 1045 | 1100 | 7.7 | 3 of 3 | 4 |
