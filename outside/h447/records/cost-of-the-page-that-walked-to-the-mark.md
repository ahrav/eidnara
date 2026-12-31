# The costs of the page that walked the decisions down to the mark whatever the limit (commit 7994db891e), run 16:51 to 16:59 UTC

These rows were read from `cost-10-2.jsonl`, `cost-1000-2.jsonl` and `cost-10000-2.jsonl` as they stood at 16:59 UTC on 31 December,
by `cost3.jq`, `cost4.jq` and the last command of this note. A later run of the final page (commit dcb7dab16a) took the
same file names, so the records of this run are these rows alone.

Finds alone, median (range) in ms: records | made since | named | Find of the mark | Find of two words of the records made since | Find of the saved query | the saved query again minus itself

| 11 | 0 | 0 | 2.55 (2.44 to 2.64) | 0.93 (0.9 to 0.97) | 3.01 (2.87 to 4.39) | -0.04 (-1.02 to 0.16) |
| 11 | 1 | 1 | 4.4 (4.23 to 4.56) | 2.87 (2.78 to 3.11) | 2.93 (2.8 to 4.06) | -0.05 (-0.84 to 0.22) |
| 11 | 10 | 10 | 6.59 (6.45 to 6.71) | 5.29 (5.13 to 5.34) | 3.07 (2.89 to 4.14) | -0.1 (-0.83 to 0.05) |
| 11 | 100 | 32 of 100, cut | 15.91 (15.83 to 16.5) | 12.16 (12.04 to 12.3) | 3.89 (3.78 to 4.98) | -0.28 (-0.77 to -0.09) |
| 1001 | 0 | 0 | 2.81 (2.77 to 2.94) | 6.91 (6.81 to 7.01) | 9.08 (8.91 to 9.95) | -0.16 (-1.03 to -0.01) |
| 1001 | 1 | 1 | 4.65 (4.58 to 5.1) | 8.87 (8.77 to 8.96) | 8.92 (8.78 to 9.83) | -0.01 (-0.84 to 0.06) |
| 1001 | 10 | 10 | 7.03 (6.9 to 7.23) | 11.35 (11.27 to 11.42) | 9.08 (8.99 to 10.06) | -0.07 (-1.14 to 0.05) |
| 1001 | 100 | 32 of 100, cut | 16.67 (16.49 to 19.39) | 18.57 (18.42 to 19.97) | 10.18 (9.74 to 11.49) | -0.18 (-1.81 to 0.28) |
| 10001 | 0 | 0 | 3.59 (3.37 to 3.83) | 63.02 (62.09 to 66.25) | 66.81 (65.87 to 73.74) | -0.88 (-5.39 to 2.92) |
| 10001 | 1 | 1 | 6.1 (6.02 to 6.45) | 66.12 (65.45 to 71.82) | 66.05 (65.25 to 71.47) | 0.04 (-2.44 to 1.49) |
| 10001 | 10 | 10 | 8.13 (7.83 to 10.17) | 68.31 (67.75 to 86.78) | 65.77 (65.1 to 80.1) | -0.24 (-9.62 to 12.49) |
| 10001 | 100 | 32 of 100, cut | 18.04 (17.9 to 18.7) | 63 (62.42 to 67.25) | 67.34 (66.47 to 71.82) | -0.85 (-2.72 to -0.2) |

The first half of the task with the mark, whole, once a size: 31 ms at 11 records, 96 ms at 1,001, 184 ms at 10,001
(`jq -r '"\(.records) first half with the mark: \(.mark_first_half_ms) ms"'`).
