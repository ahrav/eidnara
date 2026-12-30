# Seat h322: the tables (405 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 190 | 190 | 210 | 104 | 52 | 53 | 1 |
| pi | Lw: listed, Eidnara folds, window of 200,000 tokens | 20 | 20 | 18 | 6 | 7 | 5 | 0 |
| pi | H: listed, the harness folds | 42 | 42 | 36 | 10 | 13 | 13 | 0 |
| pi | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| oc | L: listed, Eidnara folds | 108 | 108 | 104 | 35 | 32 | 36 | 1 |
| oc | Lw: listed, Eidnara folds, window of 200,000 tokens | 12 | 12 | 10 | 3 | 4 | 3 | 0 |
| oc | H: listed, the harness folds | 29 | 29 | 26 | 9 | 9 | 8 | 0 |
| oc | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| all | | 405 | | 404 | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: start D5; plant-1 T11/P11/D3/B2; plant-2 T11/P11/D4; plain D14/T3/P6; fail-bash D20/T7/P4; quiet T4/P2/D7; fold D57/T9/P13; quote D2/T1/P3; memory D5/T4/P4; search D3/T6/P4; restart T1/P2; fork T2/P1; plant-3 T6/P4; list-off T2/P1; list-on T2; compact T2/P1; last-fold T1/P4
- oc: plant-1 T6/P6/D1; plant-2 T4/P3/B2; plain T5/D1/P4; fail-bash T5/P6/D3; quiet D4/T2/P1; scan-planted D1; fold D33/T9/P12; quote D1/T2/P1; memory D2/T3/P3; search D1/T2/P1; restart P1; fork T1; plant-3 T3/P3; list-off P1; list-on T1; compact T1/P2; last-fold T1/P3

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 28× pwrite64 eidnara/context/store.db-wal; 16× fsync eidnara/context/store.db-wal; 11× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 11× pwrite64 eidnara/context/.inspect-../store.db; 10× pwrite64 (resumed; its file stands in the line before); 6× fsync (resumed; its file stands in the line before); 5× renameat2 eidnara/context/kernel/artifacts/objects; 5× renameat2 eidnara/context/kernel/artifacts/tmp; 5× write anon_inode:(eventfd); 5× pwrite64 eidnara/context/.inspect-../store.db-shm; 4× fsync eidnara/context/kernel/kernel.sqlite-wal; 3× fsync eidnara/context/kernel/artifacts/objects/.dir-..tmp; 3× fsync eidnara/context/kernel/artifacts/objects; 2× ? (resumed; its file stands in the line before); 2× fsync eidnara/context/.inspect-../store.db; 2× pwrite64 eidnara/context/store.db; 1× write (resumed; its file stands in the line before); 1× fsync eidnara/context/store.db
- oc: 13× pwrite64 eidnara/context/store.db-wal; 12× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 6× renameat2 eidnara/context/kernel/artifacts/tmp; 4× fsync eidnara/context/store.db-wal; 3× pwrite64 eidnara/context/.inspect-../store.db; 2× fsync eidnara/context/kernel/kernel.sqlite-wal; 2× fsync (resumed; its file stands in the line before); 2× pwrite64 eidnara/context/store.db; 1× fsync eidnara/context/kernel/artifacts/objects; 1× renameat2 (resumed; its file stands in the line before); 1× fsync eidnara/context/.inspect-../store.db

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 190 cells, 970 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 29 / 201 | 0 / 185 / 380 | 192 / 190 / 195 | 192 / 189 / 194 |
| eidnara-memory-store | 0 / 174 / 201 | 0 / 374 / 380 | 8 / 195 / 195 | 8 / 194 / 194 |
| eidnara-artifacts | 0 / 172 / 201 | 0 / 366 / 380 | 192 / 195 / 195 | 192 / 194 / 194 |
| eidnara-other-store | 0 / 18 / 201 | 0 / 0 / 380 | 0 / 0 / 195 | 0 / 0 / 194 |
| harness-store | 186 / 186 / 201 | 380 / 380 / 380 | 195 / 195 / 195 | 194 / 194 / 194 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 581** (201 of them at a kill). Files searched in them: 28995; bytes: 4525543435.
Behind the edit and the harness's summary (389 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 14, be 14, bj 14, bk 14, bm 14, bp 14, bq 14, bs 14, bt 14, l# 384, le 384, lj 384, lp 384, ls 384, lt 384, l~newline 8.
Tool results in `block_identities` at `before-edit`, median over 190 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 20 cells, 98 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 1 / 18 | 0 / 19 / 40 | 20 / 19 / 20 | 20 / 19 / 20 |
| eidnara-memory-store | 0 / 16 / 18 | 0 / 39 / 40 | 0 / 20 / 20 | 0 / 20 / 20 |
| eidnara-artifacts | 0 / 16 / 18 | 0 / 38 / 40 | 20 / 20 / 20 | 20 / 20 / 20 |
| harness-store | 18 / 18 / 18 | 40 / 40 / 40 | 20 / 20 / 20 | 20 / 20 / 20 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 58** (18 of them at a kill). Files searched in them: 2910; bytes: 465651418.
Behind the edit and the harness's summary (40 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 40, le 40, lj 40, lp 40, ls 40, lt 40.
Tool results in `block_identities` at `before-edit`, median over 20 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm H (listed, the harness folds): 42 cells, 204 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 5 / 32 | 0 / 41 / 84 | 42 / 41 / 42 | 46 / 45 / 46 |
| eidnara-memory-store | 0 / 30 / 32 | 0 / 83 / 84 | 0 / 42 / 42 | 0 / 46 / 46 |
| eidnara-artifacts | 0 / 30 / 32 | 0 / 81 / 84 | 42 / 42 / 42 | 46 / 46 / 46 |
| harness-store | 32 / 32 / 32 | 84 / 84 / 84 | 42 / 42 / 42 | 46 / 46 / 46 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 116** (32 of them at a kill). Files searched in them: 5899; bytes: 861693794.
Behind the edit and the harness's summary (88 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 2, be 2, bj 2, bk 2, bm 2, bp 2, bq 2, bs 2, bt 2, l# 88, le 88, lj 88, lp 88, ls 88, lt 88, l~newline 2.
Tool results in `block_identities` at `before-edit`, median over 42 cells: 0 under the fixed word, 0 under a digest of their bytes.

### pi, arm U (nothing listed (control)): 2 cells, 8 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 4 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **4 of 4** (0 of them at a kill). Files searched in them: 254; bytes: 37974796.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 4, le 4, lj 4, lp 4, ls 4, lt 4, l~newline 4, l~space 4.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 0 under the fixed word, 18 under a digest of their bytes.

### oc, arm L (listed, Eidnara folds): 108 cells, 536 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 13 / 97 | 0 / 105 / 216 | 108 / 107 / 110 | 112 / 110 / 113 |
| eidnara-memory-store | 0 / 86 / 97 | 0 / 216 / 216 | 77 / 110 / 110 | 110 / 113 / 113 |
| eidnara-artifacts | 0 / 83 / 97 | 0 / 216 / 216 | 108 / 110 / 110 | 113 / 113 / 113 |
| eidnara-other-store | 0 / 4 / 97 | 0 / 0 / 216 | 0 / 0 / 110 | 0 / 0 / 113 |
| harness-store | 89 / 92 / 97 | 216 / 216 / 216 | 110 / 110 / 110 | 113 / 113 / 113 |
| harness-other | 0 / 5 / 97 | 0 / 107 / 216 | 0 / 109 / 110 | 0 / 112 / 113 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 313** (97 of them at a kill). Files searched in them: 88321; bytes: 12157295176.
Behind the edit and the harness's summary (223 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 214, ba 215, be 215, bj 215, bk 215, bm 215, bp 215, bq 215, bs 215, bt 215, l# 220, le 221, lj 221, lp 221, ls 221, lt 221, l~newline 212, l~space 179.
Tool results in `block_identities` at `before-edit`, median over 108 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 12 cells, 58 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 1 / 10 | 0 / 12 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| eidnara-memory-store | 0 / 10 / 10 | 0 / 24 / 24 | 0 / 12 / 12 | 12 / 12 / 12 |
| eidnara-artifacts | 0 / 10 / 10 | 0 / 24 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| harness-store | 10 / 10 / 10 | 24 / 24 / 24 | 12 / 12 / 12 | 12 / 12 / 12 |
| harness-other | 0 / 0 / 10 | 0 / 12 / 24 | 0 / 12 / 12 | 0 / 12 / 12 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 34** (10 of them at a kill). Files searched in them: 2336; bytes: 1169464391.
Behind the edit and the harness's summary (24 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 24, ba 24, be 24, bj 24, bk 24, bm 24, bp 24, bq 24, bs 24, bt 24, l# 24, le 24, lj 24, lp 24, ls 24, lt 24, l~newline 24, l~space 12.
Tool results in `block_identities` at `before-edit`, median over 12 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm H (listed, the harness folds): 29 cells, 142 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 24 | 0 / 28 / 58 | 29 / 28 / 29 | 31 / 30 / 31 |
| eidnara-memory-store | 0 / 22 / 24 | 0 / 58 / 58 | 0 / 29 / 29 | 0 / 31 / 31 |
| eidnara-artifacts | 0 / 22 / 24 | 0 / 58 / 58 | 29 / 29 / 29 | 31 / 31 / 31 |
| harness-store | 24 / 24 / 24 | 58 / 58 / 58 | 29 / 29 / 29 | 31 / 31 / 31 |
| harness-other | 0 / 2 / 24 | 0 / 29 / 58 | 0 / 29 / 29 | 0 / 31 / 31 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 82** (24 of them at a kill). Files searched in them: 5710; bytes: 2768345715.
Behind the edit and the harness's summary (60 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 60, ba 60, be 60, bj 60, bk 60, bm 60, bp 60, bq 60, bs 60, bt 60, l# 60, le 60, lj 60, lp 60, ls 60, lt 60, l~newline 60, l~space 31.
Tool results in `block_identities` at `before-edit`, median over 29 cells: 0 under the fixed word, 0 under a digest of their bytes.

### oc, arm U (nothing listed (control)): 2 cells, 8 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 4 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 0 / 0 / 0 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-other | 0 / 0 / 0 | 0 / 2 / 4 | 0 / 2 / 2 | 0 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **4 of 4** (0 of them at a kill). Files searched in them: 324; bytes: 140921261.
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
| pi | 1275 / 1280 | 1275 / 1280 | 1275 / 1280 | 0 / 1280 |
| oc | 744 / 744 | 744 / 744 | 744 / 744 | 0 / 744 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 60 (264) | 10079 | 0 (239) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 18 (264) | 1003520 | 0 (239) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 18 (264) | 4124152 | 0 (239) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 18 (264) | 32768 | 0 (239) | 0 |
| pi | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (264) | 250 | 6 (239) | 15 |
| pi | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (264) | 715 | 6 (239) | 15 |
| oc | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 23 (140) | 10083 | 0 (136) | 0 |
| oc | `home/.npm/_cacache/content-v2/sha512/2f/98/<hex>` | 2 (140) | 27721952 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/28/52/<hex>` | 2 (140) | 1141899 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/de/77/<hex>` | 2 (140) | 213776 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/22/7c/<hex>` | 2 (140) | 76180 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/d6/d0/<hex>` | 2 (140) | 640019 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/5a/08/<hex>` | 2 (140) | 1041501 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/5a/75/<hex>` | 2 (140) | 29227 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/c9/4a/<hex>` | 2 (140) | 7238141 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/b0/bb/<hex>` | 2 (140) | 468913 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/ae/56/<hex>` | 2 (140) | 472007 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/c4/e5/<hex>` | 2 (140) | 56262 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/14/df/<hex>` | 2 (140) | 80909 | 2 (136) | 6 |
| oc | `home/.npm/_cacache/content-v2/sha512/14/33/<hex>` | 2 (140) | 157005 | 2 (136) | 6 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 5 | 43 | 1 and 34 | 18 | 25 | not recorded | not recorded | 14; before the edit not recorded, by the end 0, of 5 |
| pi | L, with a kill | 185 | 43 | 1 and 34 | 18 | 25 | 42, 1976 | 0 in 1 cells | 14; before the edit 0, by the end 0, of 185 |
| pi | Lw, no kill | 2 | 43 | 1 and 37 | 24 | 31 | 43, 50780 | 0 in 2 cells | 9; before the edit not recorded, by the end 0, of 2 |
| pi | Lw, with a kill | 18 | 43 | 1 and 37 | 24 | 31 | 42, 51023 | 0 in 18 cells | 9; before the edit not recorded, by the end 0, of 18 |
| pi | H, no kill | 6 | 59 | 1 and 58 | 57 | 57 | not recorded | not recorded | 0; before the edit not recorded, by the end 0, of 6 |
| pi | H, with a kill | 36 | 59 | 1 and 58 | 57 | 57 | not recorded | not recorded | 0; before the edit not recorded, by the end 0, of 36 |
| pi | U, no kill | 2 | 43 | 1 and 37 | 25 | 25 | not recorded | not recorded | 14; before the edit not recorded, by the end 2, of 2 |
| oc | L, no kill | 8 | 45 | 2 and 37 | 22 | 27 | not recorded | not recorded | 17; before the edit not recorded, by the end 8, of 8 |
| oc | L, with a kill | 100 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 3 cells | 17; before the edit 0, by the end 98, of 100 |
| oc | Lw, no kill | 2 | 45 | 2 and 38 | 25 | 35 | 44, 50999 | 0 in 2 cells | 10; before the edit not recorded, by the end 2, of 2 |
| oc | Lw, with a kill | 10 | 45 | 2 and 38 | 26 | 35 | 44, 50999 | 3 in 10 cells | 10; before the edit not recorded, by the end 10, of 10 |
| oc | H, no kill | 3 | 45 | 2 and 44 | 43 | 43 | not recorded | not recorded | 0; before the edit not recorded, by the end 0, of 3 |
| oc | H, with a kill | 26 | 45 | 2 and 44 | 43 | 43 | not recorded | not recorded | 0; before the edit not recorded, by the end 0, of 26 |
| oc | U, no kill | 2 | 45 | 2 and 39 | 26 | 26 | not recorded | not recorded | 18; before the edit not recorded, by the end 2, of 2 |
