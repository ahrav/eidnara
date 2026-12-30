# Seat h322: the tables (425 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 200 | 200 | 222 | 106 | 52 | 53 | 11 |
| pi | Lw: listed, Eidnara folds, window of 200,000 tokens | 20 | 20 | 18 | 6 | 7 | 5 | 0 |
| pi | H: listed, the harness folds | 44 | 44 | 37 | 8 | 13 | 13 | 3 |
| pi | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| oc | L: listed, Eidnara folds | 113 | 113 | 108 | 34 | 32 | 36 | 6 |
| oc | Lw: listed, Eidnara folds, window of 200,000 tokens | 12 | 12 | 10 | 3 | 4 | 3 | 0 |
| oc | H: listed, the harness folds | 32 | 32 | 28 | 8 | 9 | 9 | 2 |
| oc | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| all | | 425 | | 423 | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: start D5; plant-1 D2/T11/P11/B8; plant-2 D5/T11/P11/B6; plain D17/T3/P6; fail-bash D21/T7/P4/B2; quiet D14/T4/P2; fold D49/T9/P13/B6; quote D2/T1/P3; memory D3/T4/P4/B2; search D2/T6/P4/B2; restart T1/P2; fork T2/P1; plant-3 T6/P4/B2; list-off T2/P1; list-on T2; compact T2/P1; last-fold P4/T1
- oc: start D1; plant-1 T6/P6/B2; plant-2 T4/P3/B4; plain D4/T5/P5/B2; fail-bash T5/P6/B2; quiet D3/T2/P1; scan-planted D1; fold D34/T9/P12/B4; quote T2/B2/P1; memory D2/T3/P3; search T2/P1; restart P1; fork T1; plant-3 T3/P3; list-off P1; list-on T1; compact T1/P2; last-fold P3/T1

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 21× pwrite64 eidnara/context/store.db-wal; 18× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 15× fsync eidnara/context/store.db-wal; 11× pwrite64 eidnara/context/.inspect-../store.db; 7× pwrite64 (resumed; its file stands in the line before); 7× fsync eidnara/context/kernel/kernel.sqlite-wal; 7× pwrite64 eidnara/context/.inspect-../store.db-shm; 6× renameat2 eidnara/context/kernel/artifacts/tmp; 5× write anon_inode:(eventfd); 5× fsync (resumed; its file stands in the line before); 5× fsync eidnara/context/kernel/artifacts/objects; 3× renameat2 eidnara/context/kernel/artifacts/objects; 2× ? (resumed; its file stands in the line before); 2× pwrite64 eidnara/context/store.db; 2× fsync eidnara/context/.inspect-../store.db; 2× fsync eidnara/context/store.db; 1× renameat2 (resumed; its file stands in the line before); 1× fsync eidnara/context/kernel/artifacts/objects/.dir-..tmp
- oc: 14× pwrite64 eidnara/context/store.db-wal; 9× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 3× renameat2 eidnara/context/kernel/artifacts/tmp; 3× pwrite64 eidnara/context/kernel/kernel.sqlite; 3× pwrite64 eidnara/context/.inspect-../store.db; 2× pwrite64 (resumed; its file stands in the line before); 2× fsync (resumed; its file stands in the line before); 2× fsync eidnara/context/store.db-wal; 2× renameat2 eidnara/context/kernel/artifacts/objects; 1× fsync eidnara/context/kernel; 1× fsync eidnara/context/kernel/kernel.sqlite; 1× pwrite64 eidnara/context/store.db; 1× pwrite64 eidnara/context/.inspect-../store.db-shm; 1× fsync eidnara/context/.inspect-../store.db

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 200 cells, 1022 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 30 / 213 | 0 / 193 / 400 | 202 / 198 / 205 | 202 / 197 / 204 |
| eidnara-memory-store | 0 / 185 / 213 | 0 / 394 / 400 | 9 / 205 / 205 | 9 / 204 / 204 |
| eidnara-artifacts | 0 / 183 / 213 | 0 / 387 / 400 | 202 / 205 / 205 | 202 / 204 / 204 |
| eidnara-other-store | 0 / 20 / 213 | 0 / 0 / 400 | 0 / 0 / 205 | 0 / 0 / 204 |
| harness-store | 199 / 199 / 213 | 400 / 400 / 400 | 205 / 205 / 205 | 204 / 204 / 204 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 613** (213 of them at a kill). Files searched in them: 30571; bytes: 4733761626.
Behind the edit and the harness's summary (409 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 18, be 18, bj 18, bk 18, bm 18, bp 18, bq 18, bs 18, bt 18, l# 404, le 404, lj 404, lp 404, ls 404, lt 404, l~newline 14.
Tool results in `block_identities` at `before-edit`, median over 200 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 20 cells, 98 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 18 | 0 / 20 / 40 | 20 / 20 / 20 | 20 / 20 / 20 |
| eidnara-memory-store | 0 / 16 / 18 | 0 / 39 / 40 | 0 / 20 / 20 | 0 / 20 / 20 |
| eidnara-artifacts | 0 / 16 / 18 | 0 / 38 / 40 | 20 / 20 / 20 | 20 / 20 / 20 |
| harness-store | 18 / 18 / 18 | 40 / 40 / 40 | 20 / 20 / 20 | 20 / 20 / 20 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 58** (18 of them at a kill). Files searched in them: 2927; bytes: 471056739.
Behind the edit and the harness's summary (40 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 40, le 40, lj 40, lp 40, ls 40, lt 40.
Tool results in `block_identities` at `before-edit`, median over 20 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm H (listed, the harness folds): 44 cells, 213 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 4 / 33 | 0 / 44 / 88 | 44 / 44 / 44 | 48 / 48 / 48 |
| eidnara-memory-store | 0 / 30 / 33 | 0 / 87 / 88 | 0 / 44 / 44 | 0 / 48 / 48 |
| eidnara-artifacts | 0 / 30 / 33 | 0 / 85 / 88 | 44 / 44 / 44 | 48 / 48 / 48 |
| harness-store | 33 / 33 / 33 | 88 / 88 / 88 | 44 / 44 / 44 | 48 / 48 / 48 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 121** (33 of them at a kill). Files searched in them: 6118; bytes: 881649751.
Behind the edit and the harness's summary (92 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 92, le 92, lj 92, lp 92, ls 92, lt 92, l~newline 4.
Tool results in `block_identities` at `before-edit`, median over 44 cells: 0 under the fixed word, 0 under a digest of their bytes.

### pi, arm U (nothing listed (control)): 2 cells, 8 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 4 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **4 of 4** (0 of them at a kill). Files searched in them: 254; bytes: 37921360.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 4, le 4, lj 4, lp 4, ls 4, lt 4, l~newline 4, l~space 4.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 0 under the fixed word, 18 under a digest of their bytes.

### oc, arm L (listed, Eidnara folds): 113 cells, 560 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 12 / 101 | 0 / 109 / 226 | 113 / 111 / 115 | 117 / 114 / 118 |
| eidnara-memory-store | 0 / 89 / 101 | 0 / 226 / 226 | 105 / 115 / 115 | 118 / 118 / 118 |
| eidnara-artifacts | 0 / 86 / 101 | 0 / 226 / 226 | 113 / 115 / 115 | 118 / 118 / 118 |
| eidnara-other-store | 0 / 5 / 101 | 0 / 0 / 226 | 0 / 0 / 115 | 0 / 0 / 118 |
| harness-store | 92 / 95 / 101 | 226 / 226 / 226 | 115 / 115 / 115 | 118 / 118 / 118 |
| harness-other | 0 / 5 / 101 | 0 / 112 / 226 | 0 / 114 / 115 | 0 / 117 / 118 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 327** (101 of them at a kill). Files searched in them: 89212; bytes: 12577204299.
Behind the edit and the harness's summary (233 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 222, ba 223, be 223, bj 223, bk 223, bm 223, bp 223, bq 223, bs 223, bt 223, l# 230, le 231, lj 231, lp 231, ls 231, lt 231, l~newline 220, l~space 213.
Tool results in `block_identities` at `before-edit`, median over 113 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 12 cells, 58 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 1 / 10 | 0 / 12 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| eidnara-memory-store | 0 / 10 / 10 | 0 / 24 / 24 | 0 / 12 / 12 | 12 / 12 / 12 |
| eidnara-artifacts | 0 / 10 / 10 | 0 / 24 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| harness-store | 10 / 10 / 10 | 24 / 24 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| harness-other | 0 / 0 / 10 | 0 / 12 / 24 | 0 / 12 / 12 | 0 / 12 / 12 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 34** (10 of them at a kill). Files searched in them: 2335; bytes: 1168336092.
Behind the edit and the harness's summary (24 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 24, ba 24, be 24, bj 24, bk 24, bm 24, bp 24, bq 24, bs 24, bt 24, l# 24, le 24, lj 24, lp 24, ls 24, lt 24, l~newline 24, l~space 12.
Tool results in `block_identities` at `before-edit`, median over 12 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm H (listed, the harness folds): 32 cells, 156 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 26 | 0 / 32 / 64 | 32 / 32 / 32 | 34 / 34 / 34 |
| eidnara-memory-store | 0 / 24 / 26 | 0 / 64 / 64 | 0 / 32 / 32 | 0 / 34 / 34 |
| eidnara-artifacts | 0 / 24 / 26 | 0 / 64 / 64 | 32 / 32 / 32 | 34 / 34 / 34 |
| harness-store | 26 / 26 / 26 | 64 / 64 / 64 | 32 / 32 / 32 | 34 / 34 / 34 |
| harness-other | 0 / 2 / 26 | 0 / 32 / 64 | 0 / 32 / 32 | 0 / 34 / 34 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 90** (26 of them at a kill). Files searched in them: 6213; bytes: 3014585564.
Behind the edit and the harness's summary (66 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 66, ba 66, be 66, bj 66, bk 66, bm 66, bp 66, bq 66, bs 66, bt 66, l# 66, le 66, lj 66, lp 66, ls 66, lt 66, l~newline 66, l~space 34.
Tool results in `block_identities` at `before-edit`, median over 32 cells: 0 under the fixed word, 0 under a digest of their bytes.

### oc, arm U (nothing listed (control)): 2 cells, 8 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 4 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-other | 0 / 0 / 0 | 0 / 2 / 4 | 0 / 2 / 2 | 0 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **4 of 4** (0 of them at a kill). Files searched in them: 324; bytes: 141112282.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 4, ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 4, le 4, lj 4, lp 4, ls 4, lt 4, l~newline 4, l~space 4.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 0 under the fixed word, 28 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |
| pi | eidnara-kernel-store | l# lm (8 / 8) |
| pi | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| pi | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| pi | harness-store | la ld le lj lk lm lp lq ls lt l~escaped l~space (8 / 8) |
| oc | eidnara-kernel-store | l# lm (8 / 8) |
| oc | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| oc | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| oc | harness-store | la le lj lk lm lp lq ls lt l~escaped l~space (8 / 8) |
| oc | harness-other | la (6 / 8) |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 1336 / 1341 | 1336 / 1341 | 1336 / 1341 | 0 / 1341 |
| oc | 782 / 782 | 782 / 782 | 782 / 782 | 0 / 782 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 68 (277) | 10079 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 20 (277) | 929792 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 20 (277) | 4124152 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 20 (277) | 32768 | 0 (250) | 0 |
| pi | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (277) | 250 | 6 (250) | 16 |
| pi | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (277) | 713 | 6 (250) | 15 |
| oc | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 28 (146) | 10083 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 5 (146) | 868352 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 5 (146) | 4095336 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 5 (146) | 32768 | 0 (141) | 0 |
| oc | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (146) | 250 | 2 (141) | 5 |
| oc | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (146) | 712 | 1 (141) | 2 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 5 | 43 | 1 and 34 | 18 | 25 | 43, 1981 | 0 in 5 cells | 14; before the edit 0, by the end 0, of 5 |
| pi | L, with a kill | 195 | 43 | 1 and 34 | 18 | 25 | 42, 2270 | 0 in 195 cells | 14; before the edit 0, by the end 0, of 195 |
| pi | Lw, no kill | 2 | 43 | 1 and 37 | 24 | 31 | 43, 50780 | 0 in 2 cells | 9; before the edit 0, by the end 0, of 2 |
| pi | Lw, with a kill | 18 | 43 | 1 and 37 | 24 | 31 | 43, 51023 | 0 in 18 cells | 9; before the edit 0, by the end 0, of 18 |
| pi | H, no kill | 7 | 59 | 1 and 58 | 57 | 57 | 39, 17 | 0 in 7 cells | 0; before the edit 0, by the end 0, of 7 |
| pi | H, with a kill | 37 | 59 | 1 and 58 | 57 | 57 | 37, 17 | 0 in 37 cells | 0; before the edit 0, by the end 0, of 37 |
| pi | U, no kill | 2 | 43 | 1 and 37 | 25 | 25 | 43, 1713 | 6 in 2 cells | 14; before the edit 2, by the end 2, of 2 |
| oc | L, no kill | 10 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 10 cells | 17; before the edit 0, by the end 10, of 10 |
| oc | L, with a kill | 103 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 103 cells | 17; before the edit 0, by the end 103, of 103 |
| oc | Lw, no kill | 2 | 45 | 2 and 38 | 25 | 35 | 44, 50999 | 0 in 2 cells | 10; before the edit 0, by the end 2, of 2 |
| oc | Lw, with a kill | 10 | 45 | 2 and 38 | 26 | 35 | 44, 50999 | 3 in 10 cells | 10; before the edit 0, by the end 10, of 10 |
| oc | H, no kill | 4 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 4 cells | 0; before the edit 0, by the end 0, of 4 |
| oc | H, with a kill | 28 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 28 cells | 0; before the edit 0, by the end 0, of 28 |
| oc | U, no kill | 2 | 45 | 2 and 39 | 26 | 26 | 44, 8622 | 4 in 2 cells | 18; before the edit 2, by the end 2, of 2 |
