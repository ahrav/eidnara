# Seat h322: the tables (523 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 268 | 268 | 283 | 117 | 68 | 62 | 12 | 18 | 6 |
| pi | Lw: listed, Eidnara folds, window of 200,000 tokens | 22 | 22 | 20 | 6 | 7 | 5 | 0 | 2 | 0 |
| pi | H: listed, the harness folds | 44 | 44 | 37 | 8 | 13 | 13 | 3 | 0 | 0 |
| pi | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| oc | L: listed, Eidnara folds | 139 | 139 | 131 | 38 | 38 | 40 | 7 | 8 | 0 |
| oc | Lw: listed, Eidnara folds, window of 200,000 tokens | 14 | 14 | 12 | 3 | 4 | 3 | 0 | 2 | 0 |
| oc | H: listed, the harness folds | 32 | 32 | 28 | 8 | 9 | 9 | 2 | 0 | 0 |
| oc | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | | 523 | | 511 | | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: start D5; plant-1 D2/T12/P12/B8; plant-2 D5/T12/P12/B6; plain D18/T3/P6; fail-bash D22/T8/P4/B2; quiet D14/T5/P3; fold D52/T11/P14/B6/F11/M3; quote D4/T1/P4; memory D3/T4/P4/B2; search D6/T8/P4/B2; step-back T4/P3/B2; restart T2/P3; fork T3/P1; plant-3 T8/P4/B2; list-off T2/P1; list-on T2; compact T2/P1; last-fold P4/T1/F9/M3
- oc: start D1; plant-1 T6/P6/B2; plant-2 T4/P3/B4; plain D4/T5/P5/B2; fail-bash T5/P6/B2; quiet D3/T2/P1; scan-planted D1; fold D34/T9/P12/B4/F6; quote T2/B2/P1/D1; memory D3/T3/P3; search T2/P1; step-back T2/P2/D2; restart P2/T2/B2; fork T2/P1; plant-3 T4/P3; list-off P1; list-on T1; compact T1/P2; last-fold P3/T1/F4

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 23× pwrite64 eidnara/context/store.db-wal; 22× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 16× fsync eidnara/context/store.db-wal; 11× pwrite64 eidnara/context/.inspect-../store.db; 8× pwrite64 (resumed; its file stands in the line before); 8× fsync (resumed; its file stands in the line before); 7× fsync eidnara/context/kernel/kernel.sqlite-wal; 7× pwrite64 eidnara/context/.inspect-../store.db-shm; 6× renameat2 eidnara/context/kernel/artifacts/tmp; 5× write anon_inode:(eventfd); 5× fsync eidnara/context/kernel/artifacts/objects; 3× renameat2 eidnara/context/kernel/artifacts/objects; 2× ? (resumed; its file stands in the line before); 2× pwrite64 eidnara/context/store.db; 2× fsync eidnara/context/.inspect-../store.db; 2× fsync eidnara/context/store.db; 1× renameat2 (resumed; its file stands in the line before); 1× fsync eidnara/context/kernel/artifacts/objects/.dir-..tmp
- oc: 14× pwrite64 eidnara/context/store.db-wal; 12× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 3× renameat2 eidnara/context/kernel/artifacts/tmp; 3× pwrite64 eidnara/context/kernel/kernel.sqlite; 3× pwrite64 eidnara/context/.inspect-../store.db; 2× pwrite64 (resumed; its file stands in the line before); 2× fsync (resumed; its file stands in the line before); 2× pwrite64 eidnara/context/store.db; 2× fsync eidnara/context/store.db-wal; 2× renameat2 eidnara/context/kernel/artifacts/objects; 1× fsync eidnara/context/kernel; 1× fsync eidnara/context/kernel/kernel.sqlite; 1× pwrite64 eidnara/context/.inspect-../store.db-shm; 1× fsync eidnara/context/.inspect-../store.db

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 268 cells, 1379 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 49 / 274 | 0 / 261 / 536 | 270 / 266 / 273 | 294 / 289 / 296 |
| eidnara-memory-store | 0 / 244 / 274 | 0 / 530 / 536 | 12 / 273 / 273 | 12 / 296 / 296 |
| eidnara-artifacts | 0 / 242 / 274 | 0 / 522 / 536 | 270 / 273 / 273 | 294 / 296 / 296 |
| eidnara-other-store | 0 / 20 / 274 | 0 / 0 / 536 | 0 / 0 / 273 | 0 / 0 / 296 |
| harness-store | 260 / 260 / 274 | 536 / 536 / 536 | 273 / 273 / 273 | 296 / 296 / 296 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 810** (274 of them at a kill). Files searched in them: 41174; bytes: 6574709472.
Behind the edit and the harness's summary (569 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 50, be 50, bj 50, bk 50, bm 50, bp 50, bq 50, bs 50, bt 50, l# 564, le 564, lj 564, lp 564, ls 564, lt 564, l~newline 90.
Tool results in `block_identities` at `before-edit`, median over 268 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 22 cells, 110 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 22 | 0 / 22 / 44 | 22 / 22 / 22 | 22 / 22 / 22 |
| eidnara-memory-store | 0 / 20 / 22 | 0 / 43 / 44 | 0 / 22 / 22 | 0 / 22 / 22 |
| eidnara-artifacts | 0 / 20 / 22 | 0 / 42 / 44 | 22 / 22 / 22 | 22 / 22 / 22 |
| harness-store | 22 / 22 / 22 | 44 / 44 / 44 | 22 / 22 / 22 | 22 / 22 / 22 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 66** (22 of them at a kill). Files searched in them: 3337; bytes: 548562565.
Behind the edit and the harness's summary (44 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 44, le 44, lj 44, lp 44, ls 44, lt 44, l~newline 4.
Tool results in `block_identities` at `before-edit`, median over 22 cells: 11 under the fixed word, 7 under a digest of their bytes.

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

### oc, arm L (listed, Eidnara folds): 139 cells, 695 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 26 / 124 | 0 / 135 / 278 | 139 / 137 / 141 | 151 / 148 / 152 |
| eidnara-memory-store | 0 / 112 / 124 | 0 / 278 / 278 | 115 / 141 / 141 | 152 / 152 / 152 |
| eidnara-artifacts | 0 / 109 / 124 | 0 / 278 / 278 | 139 / 141 / 141 | 152 / 152 / 152 |
| eidnara-other-store | 0 / 5 / 124 | 0 / 0 / 278 | 0 / 0 / 141 | 0 / 0 / 152 |
| harness-store | 115 / 118 / 124 | 278 / 278 / 278 | 141 / 141 / 141 | 152 / 152 / 152 |
| harness-other | 0 / 7 / 124 | 0 / 137 / 278 | 0 / 139 / 141 | 0 / 150 / 152 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 402** (124 of them at a kill). Files searched in them: 94687; bytes: 15190195762.
Behind the edit and the harness's summary (293 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 248, ba 249, be 249, bj 249, bk 249, bm 249, bp 249, bq 249, bs 249, bt 249, l# 290, le 291, lj 291, lp 291, ls 291, lt 291, l~newline 280, l~space 256.
Tool results in `block_identities` at `before-edit`, median over 139 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 14 cells, 70 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 1 / 14 | 0 / 14 / 28 | 14 / 14 / 14 | 14 / 14 / 14 |
| eidnara-memory-store | 0 / 14 / 14 | 0 / 28 / 28 | 0 / 14 / 14 | 14 / 14 / 14 |
| eidnara-artifacts | 0 / 14 / 14 | 0 / 28 / 28 | 14 / 14 / 14 | 14 / 14 / 14 |
| harness-store | 14 / 14 / 14 | 28 / 28 / 28 | 14 / 14 / 14 | 14 / 14 / 14 |
| harness-other | 0 / 0 / 14 | 0 / 14 / 28 | 0 / 14 / 14 | 0 / 14 / 14 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 42** (14 of them at a kill). Files searched in them: 2879; bytes: 1449860295.
Behind the edit and the harness's summary (28 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 28, ba 28, be 28, bj 28, bk 28, bm 28, bp 28, bq 28, bs 28, bt 28, l# 28, le 28, lj 28, lp 28, ls 28, lt 28, l~newline 28, l~space 14.
Tool results in `block_identities` at `before-edit`, median over 14 cells: 18 under the fixed word, 10 under a digest of their bytes.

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
| pi | 1705 / 1710 | 1705 / 1710 | 1705 / 1710 | 0 / 1710 |
| oc | 929 / 929 | 929 / 929 | 929 / 929 | 0 / 929 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 81 (340) | 10079 | 0 (313) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 20 (340) | 929792 | 0 (313) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 20 (340) | 4124152 | 0 (313) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 20 (340) | 32768 | 0 (313) | 0 |
| pi | `<data root>/eidnara/model_execution/runs/model_execution-pi-<hex>-<pid>-<time>-<hex>/pi-model_execution-extension.mjs` | 7 (340) | 13697 | 0 (313) | 12 |
| pi | `<data root>/eidnara/model_execution/runs/model_execution-pi-<hex>-<pid>-<time>-<hex>/system-prompt.txt` | 7 (340) | 72479 | 0 (313) | 12 |
| pi | `<data root>/eidnara/model_execution/<n>-<hex>` | 7 (340) | 175 | 0 (313) | 12 |
| pi | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (340) | 250 | 6 (313) | 16 |
| pi | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (340) | 713 | 6 (313) | 15 |
| oc | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 28 (171) | 10083 | 0 (166) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 5 (171) | 868352 | 0 (166) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 5 (171) | 4095336 | 0 (166) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 5 (171) | 32768 | 0 (166) | 0 |
| oc | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (171) | 250 | 2 (166) | 5 |
| oc | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (171) | 712 | 1 (166) | 2 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 12 | 43 | 1 and 35 | 22 | 26 | 43, 1982 | 0 in 12 cells | 13; before the edit 0, by the end 0, of 12 |
| pi | L, with a kill | 256 | 43 | 1 and 34 | 18 | 25 | 42, 2270 | 0 in 256 cells | 14; before the edit 0, by the end 0, of 256 |
| pi | Lw, no kill | 2 | 43 | 1 and 37 | 24 | 31 | 43, 50780 | 0 in 2 cells | 9; before the edit 0, by the end 0, of 2 |
| pi | Lw, with a kill | 20 | 43 | 1 and 37 | 24 | 32 | 42, 51023 | 0 in 20 cells | 9; before the edit 0, by the end 0, of 20 |
| pi | H, no kill | 7 | 59 | 1 and 58 | 57 | 57 | 39, 17 | 0 in 7 cells | 0; before the edit 0, by the end 0, of 7 |
| pi | H, with a kill | 37 | 59 | 1 and 58 | 57 | 57 | 37, 17 | 0 in 37 cells | 0; before the edit 0, by the end 0, of 37 |
| pi | U, no kill | 2 | 43 | 1 and 37 | 25 | 25 | 43, 1713 | 6 in 2 cells | 14; before the edit 2, by the end 2, of 2 |
| oc | L, no kill | 13 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 13 cells | 17; before the edit 0, by the end 13, of 13 |
| oc | L, with a kill | 126 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 126 cells | 17; before the edit 0, by the end 126, of 126 |
| oc | Lw, no kill | 2 | 45 | 2 and 38 | 25 | 35 | 44, 50999 | 0 in 2 cells | 10; before the edit 0, by the end 2, of 2 |
| oc | Lw, with a kill | 12 | 45 | 2 and 38 | 26 | 35 | 44, 50999 | 3 in 12 cells | 10; before the edit 0, by the end 12, of 12 |
| oc | H, no kill | 4 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 4 cells | 0; before the edit 0, by the end 0, of 4 |
| oc | H, with a kill | 28 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 28 cells | 0; before the edit 0, by the end 0, of 28 |
| oc | U, no kill | 2 | 45 | 2 and 39 | 26 | 26 | 44, 8622 | 4 in 2 cells | 18; before the edit 2, by the end 2, of 2 |
