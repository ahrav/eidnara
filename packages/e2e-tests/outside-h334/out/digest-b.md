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
| index_upkeep.store.file |  |  | moves | 897024 |  |  | moves | 1789952 |
| index_upkeep.store.wal |  |  | moves | 3502064 |  |  | moves | 4206584 |
| index_upkeep.store.shm |  |  | 65536 | 65536 |  |  | 65536 | 65536 |
| index_upkeep.store (the bound's figure) |  |  | moves | 4464624 |  |  | moves | 6062072 |
| index_upkeep.processor_ms |  |  | moves | moves |  |  | moves | moves |
| index_upkeep.product_calls |  |  | 4 | 0 |  |  | 4 | 0 |

The figures that move, 26 of 160:

| arm | figure | least | median | greatest | greatest less least, % of the median | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 226 | 284.5 | 390 | 57.6 | 9 of 9 | 10 |
| fresh/none | latency.p95 | 260 | 463.5 | 500 | 51.8 | 9 of 9 | 10 |
| fresh/keyed | latency.p50 | 484 | 579.5 | 688 | 35.2 | 9 of 9 | 10 |
| fresh/keyed | latency.p95 | 618 | 683 | 899 | 41.1 | 9 of 9 | 10 |
| fresh/eidnara | latency.p50 | 287 | 372.5 | 428 | 37.9 | 9 of 9 | 10 |
| fresh/eidnara | latency.p95 | 558 | 675 | 750 | 28.4 | 9 of 9 | 9 |
| fresh/eidnara | index_upkeep.store.file | 1671168 | 1671168 | 1683456 | 0.7 | 3 of 9 | 2 |
| fresh/eidnara | index_upkeep.store.wal | 5121224 | 5549704 | 5549704 | 7.7 | 3 of 9 | 2 |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 6870216 | 7286408 | 7286408 | 5.7 | 3 of 9 | 2 |
| fresh/eidnara | index_upkeep.processor_ms | 1650 | 1785 | 1830 | 10.1 | 9 of 9 | 9 |
| fresh/eidnara_off | latency.p50 | 274 | 348.5 | 479 | 58.8 | 9 of 9 | 9 |
| fresh/eidnara_off | latency.p95 | 561 | 647 | 910 | 53.9 | 9 of 9 | 10 |
| fresh/eidnara_off | index_upkeep.processor_ms | 1440 | 1505 | 1610 | 11.3 | 8 of 9 | 8 |
| aged/none | latency.p50 | 225 | 308.5 | 380 | 50.2 | 9 of 9 | 10 |
| aged/none | latency.p95 | 321 | 389.5 | 492 | 43.9 | 9 of 9 | 10 |
| aged/keyed | latency.p50 | 503 | 592 | 660 | 26.5 | 9 of 9 | 10 |
| aged/keyed | latency.p95 | 629 | 704 | 788 | 22.6 | 9 of 9 | 9 |
| aged/eidnara | latency.p50 | 251 | 365 | 528 | 75.9 | 9 of 9 | 10 |
| aged/eidnara | latency.p95 | 577 | 766.5 | 819 | 31.6 | 9 of 9 | 10 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1787904 | 1830912 | 2.5 | 9 of 9 | 4 |
| aged/eidnara | index_upkeep.store.wal | 3646264 | 5446704 | 5965824 | 42.6 | 9 of 9 | 5 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 5542712 | 7300144 | 7817216 | 31.2 | 9 of 9 | 5 |
| aged/eidnara | index_upkeep.processor_ms | 1860 | 1960 | 2030 | 8.7 | 9 of 9 | 8 |
| aged/eidnara_off | latency.p50 | 342 | 370.5 | 460 | 31.8 | 9 of 9 | 10 |
| aged/eidnara_off | latency.p95 | 579 | 673 | 931 | 52.3 | 9 of 9 | 10 |
| aged/eidnara_off | index_upkeep.processor_ms | 1530 | 1550 | 1660 | 8.4 | 9 of 9 | 6 |
