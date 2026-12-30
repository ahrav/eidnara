Series: idle, 31 bytes, 20 runs; lane, 31 bytes, 4 runs; lane, means reversed, 3 runs; lane, 24 bytes, 3 runs; lane, 47 bytes, 3 runs. A cell is the one value of a series, or its median with the least and the greatest.

| arm | figure | idle, 31 bytes | lane, 31 bytes | lane, means reversed | lane, 24 bytes | lane, 47 bytes |
| --- | --- | --- | --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 51 (49 to 52) | 53 (49 to 55) | 53 (49 to 55) | 52 (48 to 55) |
| fresh/none | latency.p95 | 70 (67 to 78) | 64.5 (62 to 67) | 64 (64 to 69) | 67 (65 to 69) | 62 (62 to 70) |
| fresh/none | tokens.tokens_in | 54853 | 54853 | 54853 | 54829 | 54905 |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 91 (90 to 92) | 90 (89 to 93) | 93 (91 to 97) | 90 (90 to 92) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 129 (115 to 132) | 130 (124 to 132) | 120 (114 to 123) | 114 (113 to 116) |
| fresh/keyed | tokens.tokens_in | 115522 | 115522 | 115522 | 115475 | 115629 |
| fresh/keyed | index_upkeep.log.bytes | 1880 | 1880 | 1880 | 1866 | 1912 |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 73.5 (72 to 78) | 73 (73 to 75) | 71 (70 to 72) | 71 (70 to 74) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 160.5 (145 to 191) | 158 (154 to 183) | 150 (149 to 189) | 159 (154 to 160) |
| fresh/eidnara | tokens.tokens_in | 89390 | 89390 | 89390 | 89366 | 89443 |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1140 (1130 to 1150) | 1210 (1200 to 1240) | 1190 (1140 to 1200) | 1140 (1120 to 1140) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 72.5 (68 to 79) | 74 (71 to 74) | 73 (71 to 81) | 71 (69 to 75) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 156.5 (131 to 167) | 152 (151 to 152) | 155 (152 to 174) | 141 (133 to 167) |
| fresh/eidnara_off | tokens.tokens_in | 87904 | 87904 | 87904 | 87877 | 87964 |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 1000 (980 to 1070) | 1110 (1100 to 1110) | 1020 (1000 to 1030) | 990 (980 to 1010) |
| aged/none | latency.p50 | 54 (51 to 62) | 50 (48 to 51) | 52 (49 to 54) | 50 (48 to 55) | 54 (50 to 55) |
| aged/none | latency.p95 | 71 (65 to 75) | 66 (64 to 74) | 69 (62 to 75) | 62 (59 to 72) | 63 (61 to 65) |
| aged/none | tokens.tokens_in | 54849 | 54849 | 54849 | 54825 | 54903 |
| aged/keyed | latency.p50 | 102 (99 to 113) | 95 (92 to 100) | 92 (90 to 99) | 92 (91 to 100) | 93 (91 to 93) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 124 (122 to 129) | 131 (127 to 132) | 125 (117 to 131) | 132 (118 to 134) |
| aged/keyed | tokens.tokens_in | 115868 | 115868 | 115868 | 115823 | 115976 |
| aged/keyed | index_upkeep.log.bytes | 3076 | 3076 | 3076 | 3034 | 3172 |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 80.5 (76 to 86) | 79 (75 to 80) | 78 (77 to 83) | 82 (76 to 92) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 148.5 (146 to 154) | 154 (151 to 156) | 160 (145 to 194) | 156 (149 to 162) |
| aged/eidnara | tokens.tokens_in | 89977 | 89977 | 89977 | 89953 | 90030 |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1794048 (1785856 to 1794048) | 1785856 (1785856 to 1794048) | 1789952 (1785856 to 1794048) | 1794048 |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 4927584 (4841064 to 5636224) | 5636224 (4841064 to 5636224) | 5183024 (4841064 to 5541464) | 4841064 (4841064 to 5096504) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 6787168 (6700648 to 7487616) | 7487616 (6700648 to 7487616) | 7038512 (6700648 to 7392856) | 6700648 (6700648 to 6956088) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1280 (1260 to 1320) | 1360 (1340 to 1390) | 1270 (1270 to 1300) | 1260 (1250 to 1300) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 68.5 (68 to 72) | 72 (71 to 77) | 81 (69 to 83) | 70 (68 to 70) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 145 (132 to 148) | 149 (147 to 164) | 160 (142 to 178) | 132 (128 to 145) |
| aged/eidnara_off | tokens.tokens_in | 87899 | 87899 | 87899 | 87874 | 87959 |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1045 (1020 to 1100) | 1100 (1100 to 1150) | 1040 (1030 to 1060) | 1020 (1020 to 1030) |

127 of 160 figures state one value in every run of every series and are left out.
