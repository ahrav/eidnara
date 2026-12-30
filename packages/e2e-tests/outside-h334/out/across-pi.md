Series: idle, 10 runs; two cores, 10 runs; load, 6 runs. A cell is the one value of a series, or its median with the least and the greatest.

| arm | figure | idle | two cores | load |
| --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 6 | 6 (5 to 8) | 145.5 (13 to 410) |
| fresh/none | latency.p95 | 8 (8 to 9) | 8 (8 to 9) | 370 (19 to 469) |
| fresh/keyed | latency.p50 | 11 (11 to 12) | 14 (13 to 15) | 246.5 (29 to 417) |
| fresh/keyed | latency.p95 | 23 (22 to 23) | 20 (20 to 22) | 491.5 (240 to 546) |
| fresh/eidnara | latency.p50 | 39 (38 to 43) | 40.5 (38 to 45) | 284.5 (151 to 419) |
| fresh/eidnara | latency.p95 | 79 (78 to 83) | 85 (82 to 126) | 505.5 (255 to 591) |
| fresh/eidnara | upkeep_tokens.tokens_in | 20557 | 20557 | 20557 (20557 to 25584) |
| fresh/eidnara | upkeep_tokens.tokens_out | 524 | 524 | 524 (524 to 617) |
| fresh/eidnara | index_upkeep.store.file | 1683456 | 1683456 | 1683456 (1679360 to 1683456) |
| fresh/eidnara | index_upkeep.store.wal | 5912264 | 5912264 (5904024 to 5912264) | 5912264 (5879304 to 5916384) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7661256 | 7661256 (7653016 to 7661256) | 7661256 (7624200 to 7665376) |
| fresh/eidnara | index_upkeep.processor_ms | 1295 (1280 to 1310) | 1110 (1100 to 1130) | 1705 (1650 to 1840) |
| fresh/eidnara | index_upkeep.product_calls | 4 | 4 | 4 (4 to 5) |
| fresh/eidnara_off | latency.p50 | 23 | 28 (22 to 32) | 206 (89 to 293) |
| fresh/eidnara_off | latency.p95 | 56 (53 to 56) | 54.5 (50 to 79) | 381 (249 to 651) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1110 (1100 to 1120) | 970 (950 to 970) | 1535 (1410 to 1580) |
| aged/none | latency.p50 | 6 (5 to 7) | 6 | 54.5 (11 to 369) |
| aged/none | latency.p95 | 7 (7 to 8) | 7 (7 to 8) | 117.5 (26 to 477) |
| aged/keyed | latency.p50 | 11 (11 to 12) | 13.5 (13 to 15) | 213 (103 to 469) |
| aged/keyed | latency.p95 | 22 (22 to 24) | 19 (19 to 22) | 477 (289 to 661) |
| aged/eidnara | latency.p50 | 40 (39 to 40) | 41 (40 to 49) | 252 (199 to 294) |
| aged/eidnara | latency.p95 | 80 (79 to 80) | 85.5 (80 to 93) | 630 (530 to 720) |
| aged/eidnara | index_upkeep.store.file | 1798144 | 1798144 | 1798144 (1794048 to 1802240) |
| aged/eidnara | index_upkeep.store.wal | 7090584 | 7090584 (7090584 to 7123544) | 7100884 (7090584 to 7148264) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 8954264 | 8954264 (8954264 to 8987224) | 8962516 (8954264 to 9016040) |
| aged/eidnara | index_upkeep.processor_ms | 1440 (1430 to 1440) | 1225 (1220 to 1240) | 1935 (1880 to 2030) |
| aged/eidnara_off | latency.p50 | 23 (23 to 27) | 37 (22 to 39) | 252 (192 to 391) |
| aged/eidnara_off | latency.p95 | 55 (53 to 56) | 53.5 (49 to 74) | 531 (419 to 593) |
| aged/eidnara_off | index_upkeep.processor_ms | 1155 (1150 to 1160) | 1000 (990 to 1010) | 1535 (1460 to 1630) |

131 of 160 figures state one value in every run of every series and are left out.
