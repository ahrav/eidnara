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
| index_upkeep.store.wal |  |  | moves | 3502064 |  |  | moves | 4206584 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | moves | 4464624 |  |  | moves | 6062072 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 25 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 59 | 64.5 | 68 | 14.0 | 8 of 9 | 6 |
| fresh/none | latency.p95 | 74 | 100 | 110 | 36.0 | 9 of 9 | 9 |
| fresh/keyed | latency.p50 | 110 | 118 | 125 | 12.7 | 8 of 9 | 8 |
| fresh/keyed | latency.p95 | 130 | 133.5 | 164 | 25.5 | 9 of 9 | 9 |
| fresh/eidnara | latency.p50 | 73 | 77.5 | 87 | 18.1 | 7 of 9 | 8 |
| fresh/eidnara | latency.p95 | 155 | 163.5 | 208 | 32.4 | 9 of 9 | 9 |
| fresh/eidnara | index_upkeep.store.wal | 5685664 | 5685664 | 5689784 | 0.1 | 2 of 9 | 2 |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7434656 | 7434656 | 7438776 | 0.1 | 2 of 9 | 2 |
| fresh/eidnara | index_upkeep.processor_ms | 1100 | 1120 | 1140 | 3.6 | 9 of 9 | 5 |
| fresh/eidnara_off | latency.p50 | 74 | 79.5 | 93 | 23.9 | 8 of 9 | 8 |
| fresh/eidnara_off | latency.p95 | 145 | 165 | 172 | 16.4 | 9 of 9 | 9 |
| fresh/eidnara_off | index_upkeep.processor_ms | 970 | 980 | 1000 | 3.1 | 8 of 9 | 4 |
| aged/none | latency.p50 | 62 | 65.5 | 71 | 13.7 | 8 of 9 | 7 |
| aged/none | latency.p95 | 84 | 96.5 | 102 | 18.7 | 9 of 9 | 7 |
| aged/keyed | latency.p50 | 122 | 126.5 | 134 | 9.5 | 8 of 9 | 8 |
| aged/keyed | latency.p95 | 136 | 147 | 161 | 17.0 | 8 of 9 | 8 |
| aged/eidnara | latency.p50 | 72 | 86.5 | 102 | 34.7 | 9 of 9 | 9 |
| aged/eidnara | latency.p95 | 164 | 171 | 201 | 21.6 | 8 of 9 | 8 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1789952 | 1830912 | 2.5 | 8 of 9 | 4 |
| aged/eidnara | index_upkeep.store.wal | 3341384 | 6629144 | 6645624 | 49.8 | 9 of 9 | 7 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 5237832 | 8484632 | 8501112 | 38.5 | 9 of 9 | 7 |
| aged/eidnara | index_upkeep.processor_ms | 1240 | 1250 | 1270 | 2.4 | 9 of 9 | 4 |
| aged/eidnara_off | latency.p50 | 75 | 87 | 122 | 54.0 | 9 of 9 | 8 |
| aged/eidnara_off | latency.p95 | 152 | 162 | 224 | 44.4 | 9 of 9 | 9 |
| aged/eidnara_off | index_upkeep.processor_ms | 1010 | 1020 | 1030 | 2.0 | 7 of 9 | 3 |
