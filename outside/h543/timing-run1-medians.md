| rows | arm | runs | build ms, median (least to most) | one end us, median of the runs' medians (least to most) | 90th us, median | cleanup us a row, median | log bytes an end, median | log bytes a cleaned row, median | checkpoint ms, median |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1000 | tip | 5 | 71.5 (71.3 to 75.1) | 2627 (2602 to 2639) | 2887 | 83.5 | 63365 | 13225 | 9.81 |
| 1000 | tip, cleanup of every class | 5 | 71.5 (71.0 to 71.7) | 2620 (2609 to 2636) | 2893 | 82.8 | 63365 | 13225 | 9.88 |
| 1000 | secure_delete, cleanup of every class | 5 | 71.6 (71.5 to 72.6) | 2612 (2606 to 2632) | 2885 | 81.8 | 64025 | 13225 | 9.08 |
| 1000 | secure_delete, FTS5 secure-delete, cleanup of every class | 5 | 71.5 (71.3 to 71.8) | 2901 (2892 to 2908) | 3095 | 81.7 | 76302 | 13184 | 8.60 |
| 10000 | tip | 5 | 1500.4 (1496.4 to 1506.8) | 2648 (2637 to 2685) | 2781 | 141.0 | 64643 | 36544 | 33.68 |
| 10000 | tip, cleanup of every class | 5 | 1502.7 (1497.9 to 1505.6) | 2644 (2639 to 2667) | 2765 | 139.0 | 64643 | 36544 | 33.68 |
| 10000 | secure_delete, cleanup of every class | 5 | 1500.4 (1498.1 to 1517.6) | 2653 (2639 to 2663) | 2790 | 140.0 | 64643 | 36544 | 33.24 |
| 10000 | secure_delete, FTS5 secure-delete, cleanup of every class | 5 | 1502.4 (1497.1 to 1510.7) | 3085 (3064 to 3101) | 3198 | 139.8 | 96655 | 36544 | 35.60 |
| 50000 | tip | 5 | 37756.1 (37037.7 to 38218.6) | 2677 (2653 to 2686) | 2838 | 157.0 | 65549 | 40746 | 44.65 |
| 50000 | tip, cleanup of every class | 5 | 37709.9 (37443.9 to 37775.1) | 2665 (2660 to 2690) | 2807 | 156.1 | 65549 | 40746 | 43.91 |
| 50000 | secure_delete, cleanup of every class | 5 | 37696.6 (37422.1 to 37978.6) | 2670 (2663 to 2703) | 2825 | 156.8 | 65714 | 40746 | 44.13 |
| 50000 | secure_delete, FTS5 secure-delete, cleanup of every class | 5 | 37700.1 (37380.6 to 37875.8) | 3354 (3323 to 3376) | 3517 | 163.9 | 103041 | 40746 | 58.82 |
