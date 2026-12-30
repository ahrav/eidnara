Runs: 20. A cell is the one value that every run states; `moves` where two runs differ; empty where the arm has no such figure.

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
| index_upkeep.store.file |  |  | 1683456 | 897024 |  |  | 1785856 | 1789952 |
| index_upkeep.store.wal |  |  | 5685664 | 3502064 |  |  | 5636224 | 4206584 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | 7434656 | 4464624 |  |  | 7487616 | 6062072 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 20 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 52 | 56 | 61 | 16.1 | 13 of 19 | 9 |
| fresh/none | latency.p95 | 67 | 70 | 78 | 15.7 | 18 of 19 | 8 |
| fresh/keyed | latency.p50 | 97 | 99.5 | 104 | 7.0 | 17 of 19 | 8 |
| fresh/keyed | latency.p95 | 129 | 133.5 | 149 | 15.0 | 18 of 19 | 13 |
| fresh/eidnara | latency.p50 | 74 | 75 | 86 | 16.0 | 14 of 19 | 8 |
| fresh/eidnara | latency.p95 | 160 | 189.5 | 199 | 20.6 | 18 of 19 | 15 |
| fresh/eidnara | index_upkeep.processor_ms | 1270 | 1280 | 1290 | 1.6 | 8 of 19 | 3 |
| fresh/eidnara_off | latency.p50 | 76 | 77 | 83 | 9.1 | 14 of 19 | 6 |
| fresh/eidnara_off | latency.p95 | 156 | 158.5 | 173 | 10.7 | 17 of 19 | 8 |
| fresh/eidnara_off | index_upkeep.processor_ms | 1060 | 1120 | 1130 | 6.3 | 10 of 19 | 5 |
| aged/none | latency.p50 | 51 | 54 | 62 | 20.4 | 19 of 19 | 9 |
| aged/none | latency.p95 | 65 | 71 | 75 | 14.1 | 16 of 19 | 8 |
| aged/keyed | latency.p50 | 99 | 102 | 113 | 13.7 | 19 of 19 | 8 |
| aged/keyed | latency.p95 | 128 | 139.5 | 148 | 14.3 | 19 of 19 | 16 |
| aged/eidnara | latency.p50 | 84 | 86 | 91 | 8.1 | 15 of 19 | 6 |
| aged/eidnara | latency.p95 | 159 | 185 | 196 | 20.0 | 19 of 19 | 11 |
| aged/eidnara | index_upkeep.processor_ms | 1420 | 1430 | 1440 | 1.4 | 14 of 19 | 3 |
| aged/eidnara_off | latency.p50 | 75 | 77 | 88 | 16.9 | 13 of 19 | 7 |
| aged/eidnara_off | latency.p95 | 153 | 157 | 162 | 5.7 | 19 of 19 | 9 |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 | 1160 | 1170 | 0.9 | 9 of 19 | 2 |
