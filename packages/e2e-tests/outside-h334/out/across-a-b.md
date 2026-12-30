Series: idle, 20 runs; load, 10 runs. A cell is the one value of a series, or its median with the least and the greatest.

| arm | figure | idle | load |
| --- | --- | --- | --- |
| fresh/none | latency.p50 | 56 (52 to 61) | 284.5 (226 to 390) |
| fresh/none | latency.p95 | 70 (67 to 78) | 463.5 (260 to 500) |
| fresh/keyed | latency.p50 | 99.5 (97 to 104) | 579.5 (484 to 688) |
| fresh/keyed | latency.p95 | 133.5 (129 to 149) | 683 (618 to 899) |
| fresh/eidnara | latency.p50 | 75 (74 to 86) | 372.5 (287 to 428) |
| fresh/eidnara | latency.p95 | 189.5 (160 to 199) | 675 (558 to 750) |
| fresh/eidnara | index_upkeep.store.file | 1683456 | 1671168 (1671168 to 1683456) |
| fresh/eidnara | index_upkeep.store.wal | 5685664 | 5549704 (5121224 to 5549704) |
| fresh/eidnara | index_upkeep.store (the bound's figure) | 7434656 | 7286408 (6870216 to 7286408) |
| fresh/eidnara | index_upkeep.processor_ms | 1280 (1270 to 1290) | 1785 (1650 to 1830) |
| fresh/eidnara_off | latency.p50 | 77 (76 to 83) | 348.5 (274 to 479) |
| fresh/eidnara_off | latency.p95 | 158.5 (156 to 173) | 647 (561 to 910) |
| fresh/eidnara_off | index_upkeep.processor_ms | 1120 (1060 to 1130) | 1505 (1440 to 1610) |
| aged/none | latency.p50 | 54 (51 to 62) | 308.5 (225 to 380) |
| aged/none | latency.p95 | 71 (65 to 75) | 389.5 (321 to 492) |
| aged/keyed | latency.p50 | 102 (99 to 113) | 592 (503 to 660) |
| aged/keyed | latency.p95 | 139.5 (128 to 148) | 704 (629 to 788) |
| aged/eidnara | latency.p50 | 86 (84 to 91) | 365 (251 to 528) |
| aged/eidnara | latency.p95 | 185 (159 to 196) | 766.5 (577 to 819) |
| aged/eidnara | index_upkeep.store.file | 1785856 | 1787904 (1785856 to 1830912) |
| aged/eidnara | index_upkeep.store.wal | 5636224 | 5446704 (3646264 to 5965824) |
| aged/eidnara | index_upkeep.store (the bound's figure) | 7487616 | 7300144 (5542712 to 7817216) |
| aged/eidnara | index_upkeep.processor_ms | 1430 (1420 to 1440) | 1960 (1860 to 2030) |
| aged/eidnara_off | latency.p50 | 77 (75 to 88) | 370.5 (342 to 460) |
| aged/eidnara_off | latency.p95 | 157 (153 to 162) | 673 (579 to 931) |
| aged/eidnara_off | index_upkeep.processor_ms | 1160 (1160 to 1170) | 1550 (1530 to 1660) |

134 of 160 figures state one value in every run of every series and are left out.
