Series: idle, 20 runs; prototype, 2 runs. A cell is the one value of a series, or its median with the least and the greatest.

| arm | figure | idle | prototype |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 52 (49 to 55) |
| fresh/none | latency.p95 | 70 (67 to 78) | 62.5 (60 to 65) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 92 (89 to 95) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 125 (120 to 130) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 68.5 (68 to 69) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 150.5 (147 to 154) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1130 |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 73 (71 to 75) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 173.5 (168 to 179) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 995 (990 to 1000) |
| aged/none | latency.p50 | 54 (51 to 62) | 50.5 (49 to 52) |
| aged/none | latency.p95 | 71 (65 to 75) | 61 (59 to 63) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 89 (88 to 90) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 133.5 (131 to 136) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 76.5 (75 to 78) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 148 (147 to 149) |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 4841064 |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 6700648 |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1260 (1250 to 1270) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 69.5 (69 to 70) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 131.5 (129 to 134) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1025 (1020 to 1030) |

137 of 160 figures state one value in every run of every series and are left out.
