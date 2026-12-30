Series: idle, 20 runs; two-cores, 10 runs. A cell is the one value of a series, or its median with the least and the greatest.

| arm | figure | idle | two-cores |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 64.5 (59 to 68) |
| fresh/none | latency.p95 | 70 (67 to 78) | 100 (74 to 110) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 118 (110 to 125) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 133.5 (130 to 164) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 77.5 (73 to 87) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 163.5 (155 to 208) |
| fresh/eidnara | index_upkeep.store.wal | 5685664 | 5685664 (5685664 to 5689784) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7434656 | 7434656 (7434656 to 7438776) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1120 (1100 to 1140) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 79.5 (74 to 93) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 165 (145 to 172) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 980 (970 to 1000) |
| aged/none | latency.p50 | 54 (51 to 62) | 65.5 (62 to 71) |
| aged/none | latency.p95 | 71 (65 to 75) | 96.5 (84 to 102) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 126.5 (122 to 134) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 147 (136 to 161) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 86.5 (72 to 102) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 171 (164 to 201) |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1789952 (1785856 to 1830912) |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 6629144 (3341384 to 6645624) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 8484632 (5237832 to 8501112) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1250 (1240 to 1270) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 87 (75 to 122) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 162 (152 to 224) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1020 (1010 to 1030) |

135 of 160 figures state one value in every run of every series and are left out.
