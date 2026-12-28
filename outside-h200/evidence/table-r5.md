Stages, in each cell in this order: n0 / n1-deleted / n3-removed.

| values | harness | road | P3 | P4 | P6 | P7 | P8 | P9 | P10 |
|---|---|---|---|---|---|---|---|---|---|
| K1-K4 | Pi | F agent note | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 2/0/0 |
| K1-K4 | Pi | G to-do entry | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 29/0/0 |
| K1-K4 | OpenCode | F agent note | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 5/0/0 | 37/34/34 | 0/0/0 |
| K1-K4 | OpenCode | G to-do entry | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 66/0/0 | 171/148/148 | 0/0/0 |
| K5, N, H | Pi | F agent note | 1/1/0 | 0/0/0 | 2/2/0 | 3/3/0 | 0/0/0 | 0/0/0 | 2/0/0 |
| K5, N, H | Pi | G to-do entry | 6/6/0 | 0/0/0 | 0/0/0 | 6/6/0 | 0/0/0 | 0/0/0 | 13/0/0 |
| K5, N, H | OpenCode | F agent note | 1/0/0 | 0/0/0 | 2/2/0 | 3/2/0 | 5/0/0 | 5/9/9 | 0/0/0 |
| K5, N, H | OpenCode | G to-do entry | 6/0/0 | 1/0/0 | 0/0/0 | 44/0/0 | 30/0/0 | 156/114/114 | 0/0/0 |

Places: P1 kernel store, live rows (the memory); P2 kernel store file and its log, raw; P3 `store.db` `tags` (a session's stored messages), live; P4 `store.db` `cache_state` (prompt text shown), live; P5 `store.db` `history_segments` (summaries), live; P6 `store.db` other tables (queue, notes, to-do, ...), live; P7 `store.db` file and its log, raw; P8 OpenCode's `opencode.db`, live rows; P9 `opencode.db` file and its log, raw; P10 Pi's session file, raw; P11 logs (daemon, plugins, OpenCode), raw; P12 other files (temporary directory, config), raw; P13 OpenCode's snapshot of the project's files (Git objects).

Places with 0 in every cell at every stage, left out of the table: P1, P2, P5, P11, P12, P13.

Cells whose count differs from the row's first value (28):
- K2 Pi road G, P10: 25/0/0 (the row shows K1: 29/0/0)
- K3 Pi road G, P10: 21/0/0 (the row shows K1: 29/0/0)
- K4 Pi road G, P10: 17/0/0 (the row shows K1: 29/0/0)
- K2 OpenCode road F, P9: 19/21/21 (the row shows K1: 37/34/34)
- K3 OpenCode road F, P9: 5/6/6 (the row shows K1: 37/34/34)
- K4 OpenCode road F, P9: 5/7/7 (the row shows K1: 37/34/34)
- K2 OpenCode road G, P8: 57/0/0 (the row shows K1: 66/0/0)
- K2 OpenCode road G, P9: 161/137/137 (the row shows K1: 171/148/148)
- K3 OpenCode road G, P8: 48/0/0 (the row shows K1: 66/0/0)
- K3 OpenCode road G, P9: 148/122/122 (the row shows K1: 171/148/148)
- K4 OpenCode road G, P8: 39/0/0 (the row shows K1: 66/0/0)
- K4 OpenCode road G, P9: 139/114/114 (the row shows K1: 171/148/148)
- N Pi road G, P3: 4/4/0 (the row shows K5: 6/6/0)
- N Pi road G, P7: 4/4/0 (the row shows K5: 6/6/0)
- N Pi road G, P10: 9/0/0 (the row shows K5: 13/0/0)
- H Pi road G, P3: 2/2/0 (the row shows K5: 6/6/0)
- H Pi road G, P7: 2/2/0 (the row shows K5: 6/6/0)
- H Pi road G, P10: 5/0/0 (the row shows K5: 13/0/0)
- N OpenCode road F, P9: 5/8/8 (the row shows K5: 5/9/9)
- H OpenCode road F, P9: 5/6/6 (the row shows K5: 5/9/9)
- N OpenCode road G, P3: 4/0/0 (the row shows K5: 6/0/0)
- N OpenCode road G, P7: 27/0/0 (the row shows K5: 44/0/0)
- N OpenCode road G, P8: 21/0/0 (the row shows K5: 30/0/0)
- N OpenCode road G, P9: 145/104/104 (the row shows K5: 156/114/114)
- H OpenCode road G, P3: 2/0/0 (the row shows K5: 6/0/0)
- H OpenCode road G, P7: 14/0/0 (the row shows K5: 44/0/0)
- H OpenCode road G, P8: 12/0/0 (the row shows K5: 30/0/0)
- H OpenCode road G, P9: 78/96/96 (the row shows K5: 156/114/114)
