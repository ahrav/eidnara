# Seat h322: the tables (120 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 117 | 103 | 108 | 56 | 0 | 52 | 0 |
| pi | U: nothing listed (control) | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| oc | U: nothing listed (control) | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| all | | 120 | | 108 | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: start D6; plant-1 D2/P9; plant-2 D3/P7; plain D3/P6; fail-bash D7/P3; quiet D3; fold D24/P8; quote D2/P2; memory D3/P3; search D2/P4; restart P1; fork P1; plant-3 P3; compact D1/P2; last-fold P3
- oc: 

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 9× pwrite64 eidnara/context/store.db-wal; 6× write anon_inode:(eventfd); 6× fsync eidnara/context/store.db-wal; 6× renameat2 eidnara/context/kernel/artifacts/tmp; 5× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 4× fsync (resumed; its file stands in the line before); 3× pwrite64 eidnara/context/store.db; 3× write (resumed; its file stands in the line before); 2× pwrite64 (resumed; its file stands in the line before); 2× renameat2 eidnara/context/kernel/artifacts/objects; 1× pwrite64 eidnara/context/kernel/kernel.sqlite; 1× ? (resumed; its file stands in the line before); 1× renameat2 eidnara/context/kernel/artifacts; 1× pwrite64 eidnara/context/.inspect-../store.db-shm; 1× pwrite64 eidnara/context/.inspect-../store.db; 1× fsync eidnara/context/kernel/kernel.sqlite-wal
- oc: 

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 117 cells, 314 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 14 / 102 | 0 / 0 / 103 | 0 / 0 / 0 | 106 / 106 / 109 |
| eidnara-memory-store | 0 / 85 / 102 | 0 / 103 / 103 | 0 / 0 / 0 | 2 / 109 / 109 |
| eidnara-artifacts | 0 / 83 / 102 | 0 / 100 / 103 | 0 / 0 / 0 | 106 / 109 / 109 |
| eidnara-other-store | 0 / 3 / 102 | 0 / 0 / 103 | 0 / 0 / 0 | 0 / 0 / 109 |
| harness-store | 90 / 90 / 102 | 103 / 103 / 103 | 0 / 0 / 0 | 109 / 109 / 109 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 205** (102 of them at a kill). Files searched in them: 8999; bytes: 1376239012.
Behind the edit and the harness's summary (109 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 3, be 3, bj 3, bk 3, bm 3, bp 3, bq 3, bs 3, bt 3, l# 106, le 106, lj 106, lp 106, ls 106, lt 106, l~newline 4.

### pi, arm U (nothing listed (control)): 2 cells, 4 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 2 / 0 / 2 | 0 / 0 / 0 | 2 / 1 / 2 |
| eidnara-memory-store | 0 / 0 / 0 | 2 / 2 / 2 | 0 / 0 / 0 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 0 / 0 | 2 / 2 / 2 | 0 / 0 / 0 | 2 / 2 / 2 |
| harness-store | 0 / 0 / 0 | 2 / 2 / 2 | 0 / 0 / 0 | 2 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **2 of 2** (0 of them at a kill). Files searched in them: 108; bytes: 15811594.
Behind the edit and the harness's summary (2 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 2, be 2, bj 2, bk 2, bm 2, bp 2, bq 2, bs 2, bt 2, l# 2, le 2, lj 2, lp 2, ls 2, lt 2, l~newline 2, l~space 1.

### oc, arm U (nothing listed (control)): 1 cells, 2 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 0 | 1 / 0 / 1 | 0 / 0 / 0 | 1 / 1 / 1 |
| eidnara-memory-store | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 1 / 1 / 1 |
| eidnara-artifacts | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 1 / 1 / 1 |
| harness-store | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 1 / 1 / 1 |
| harness-other | 0 / 0 / 0 | 0 / 0 / 1 | 0 / 0 / 0 | 0 / 1 / 1 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **1 of 1** (0 of them at a kill). Files searched in them: 77143; bytes: 1661293739.
Behind the edit and the harness's summary (1 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 1, ba 1, be 1, bj 1, bk 1, bm 1, bp 1, bq 1, bs 1, bt 1, l# 1, le 1, lj 1, lp 1, ls 1, lt 1, l~newline 1, l~space 1.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |
| pi | eidnara-kernel-store | l# lm (4 / 4) |
| pi | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (4 / 4) |
| pi | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (4 / 4) |
| pi | harness-store | la ld le lj lk lm lp lq ls lt l~escaped l~space (4 / 4) |
| oc | eidnara-kernel-store | l# lm (2 / 2) |
| oc | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (2 / 2) |
| oc | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (2 / 2) |
| oc | harness-store | la le lj lk lm lp lq ls lt l~escaped l~space (2 / 2) |
| oc | harness-other | la (1 / 2) |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 312 / 318 | 312 / 318 | 312 / 318 | 0 / 318 |
| oc | 2 / 2 | 2 / 2 | 0 / 2 | 0 / 2 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 4 | 43 | 1 and 34 | 17 | 24 | not recorded | not recorded | 14; before the edit not recorded, by the end 0, of 4 |
| pi | L, with a kill | 99 | 43 | 1 and 34 | 17 | 24 | not recorded | not recorded | 14; before the edit not recorded, by the end 0, of 99 |
| pi | U, no kill | 2 | 43 | 1 and 37 | 25 | 25 | not recorded | not recorded | 14; before the edit not recorded, by the end 1, of 2 |
| oc | U, no kill | 1 | 45 | 2 and 39 | 26 | 26 | not recorded | not recorded | 17; before the edit not recorded, by the end 1, of 1 |
