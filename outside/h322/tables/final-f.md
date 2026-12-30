# Seat h322: the tables (24 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 12 | 12 | 12 | 0 | 0 | 0 | 0 | 12 |
| pi | Lw: listed, Eidnara folds, window of 200,000 tokens | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 2 |
| oc | L: listed, Eidnara folds | 8 | 8 | 8 | 0 | 0 | 0 | 0 | 8 |
| oc | Lw: listed, Eidnara folds, window of 200,000 tokens | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 2 |
| all | | 24 | | 24 | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: fold F8; last-fold F6
- oc: fold F6; last-fold F4

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 
- oc: 

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 12 cells, 72 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 12 | 0 / 12 / 24 | 12 / 12 / 12 | 24 / 24 / 24 |
| eidnara-memory-store | 0 / 12 / 12 | 0 / 24 / 24 | 0 / 12 / 12 | 0 / 24 / 24 |
| eidnara-artifacts | 0 / 12 / 12 | 0 / 24 / 24 | 12 / 12 / 12 | 24 / 24 / 24 |
| harness-store | 12 / 12 / 12 | 24 / 24 / 24 | 12 / 12 / 12 | 24 / 24 / 24 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 36** (12 of them at a kill). Files searched in them: 1836; bytes: 326354546.
Behind the edit and the harness's summary (36 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 12, be 12, bj 12, bk 12, bm 12, bp 12, bq 12, bs 12, bt 12, l# 36, le 36, lj 36, lp 36, ls 36, lt 36, l~newline 12.
Tool results in `block_identities` at `before-edit`, median over 12 cells: 20 under the fixed word, 10 under a digest of their bytes.

### pi, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 2 cells, 12 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 4 | 0 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 4 / 4 | 0 / 4 / 4 | 0 / 2 / 2 | 0 / 2 / 2 |
| eidnara-artifacts | 0 / 4 / 4 | 0 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 4 / 4 / 4 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 8** (4 of them at a kill). Files searched in them: 410; bytes: 77505826.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 4, le 4, lj 4, lp 4, ls 4, lt 4, l~newline 4.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 20 under the fixed word, 10 under a digest of their bytes.

### oc, arm L (listed, Eidnara folds): 8 cells, 48 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 8 | 0 / 8 / 16 | 8 / 8 / 8 | 16 / 16 / 16 |
| eidnara-memory-store | 0 / 8 / 8 | 0 / 16 / 16 | 8 / 8 / 8 | 16 / 16 / 16 |
| eidnara-artifacts | 0 / 8 / 8 | 0 / 16 / 16 | 8 / 8 / 8 | 16 / 16 / 16 |
| harness-store | 8 / 8 / 8 | 16 / 16 / 16 | 8 / 8 / 8 | 16 / 16 / 16 |
| harness-other | 0 / 0 / 8 | 0 / 8 / 16 | 0 / 8 / 8 | 0 / 16 / 16 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 24** (8 of them at a kill). Files searched in them: 1640; bytes: 832603463.
Behind the edit and the harness's summary (24 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 24, ba 24, be 24, bj 24, bk 24, bm 24, bp 24, bq 24, bs 24, bt 24, l# 24, le 24, lj 24, lp 24, ls 24, lt 24, l~newline 24, l~space 24.
Tool results in `block_identities` at `before-edit`, median over 8 cells: 18 under the fixed word, 10 under a digest of their bytes.

### oc, arm Lw (listed, Eidnara folds, window of 200,000 tokens): 2 cells, 12 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 0 / 4 | 0 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 4 / 4 | 0 / 4 / 4 | 0 / 2 / 2 | 2 / 2 / 2 |
| eidnara-artifacts | 0 / 4 / 4 | 0 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 4 / 4 / 4 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-other | 0 / 0 / 4 | 0 / 2 / 4 | 0 / 2 / 2 | 0 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 8** (4 of them at a kill). Files searched in them: 544; bytes: 281524203.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 4, ba 4, be 4, bj 4, bk 4, bm 4, bp 4, bq 4, bs 4, bt 4, l# 4, le 4, lj 4, lp 4, ls 4, lt 4, l~newline 4, l~space 2.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 18 under the fixed word, 10 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 84 / 84 | 84 / 84 | 84 / 84 | 0 / 84 |
| oc | 60 / 60 | 60 / 60 | 60 / 60 | 0 / 60 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/opened-pi/<hex>-<hex>.json` | 14 (14) | 591 | 14 (14) | 56 |
| pi | `<data root>/eidnara/rust-e2e-pids.json` | 14 (14) | 316 | 14 (14) | 56 |
| pi | `<data root>/eidnara/run/host-lifecycle.json` | 14 (14) | 249 | 14 (14) | 56 |
| pi | `<data root>/eidnara/run/connection.json` | 14 (14) | 720 | 14 (14) | 56 |
| pi | `<data root>/eidnara/direct-host.log` | 14 (14) | 43624 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/<hex>.lease` | 14 (14) | 20 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/store.db` | 14 (14) | 2936832 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/store.db-wal` | 14 (14) | 4342512 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/store.db-shm` | 14 (14) | 32768 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/kernel/leases/<hex>.lease` | 14 (14) | 20 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/kernel/kernel.sqlite` | 14 (14) | 2605056 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/kernel/kernel.sqlite-wal` | 14 (14) | 4548512 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/kernel/kernel.sqlite-shm` | 14 (14) | 32768 | 14 (14) | 56 |
| pi | `<data root>/eidnara/context/kernel/acknowledged-commits` | 14 (14) | 32 | 14 (14) | 56 |
| oc | `<data root>/eidnara/rust-e2e-pids.json` | 10 (10) | 316 | 10 (10) | 40 |
| oc | `<data root>/eidnara/run/host-lifecycle.json` | 10 (10) | 249 | 10 (10) | 40 |
| oc | `<data root>/eidnara/run/connection.json` | 10 (10) | 717 | 10 (10) | 40 |
| oc | `<data root>/eidnara/direct-host.log` | 10 (10) | 40076 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/<hex>.lease` | 10 (10) | 20 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/store.db` | 10 (10) | 2699264 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/store.db-wal` | 10 (10) | 4297192 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/store.db-shm` | 10 (10) | 32768 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/leases/<hex>.lease` | 10 (10) | 20 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/kernel.sqlite` | 10 (10) | 2830336 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/kernel.sqlite-wal` | 10 (10) | 4688592 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/kernel.sqlite-shm` | 10 (10) | 32768 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/acknowledged-commits` | 10 (10) | 32 | 10 (10) | 40 |
| oc | `<data root>/eidnara/context/kernel/purge-intent.jsonl` | 10 (10) | 0 | 10 (10) | 40 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, with a kill | 12 | 43 | 1 and 42 | 37 | 38 | 43, 1981 | 0 in 12 cells | 12; before the edit 0, by the end 0, of 12 |
| pi | Lw, with a kill | 2 | 43 | 1 and 37 | 37 | 41 | 38, 50591 | 0 in 2 cells | 6; before the edit 0, by the end 0, of 2 |
| oc | L, with a kill | 8 | 45 | 2 and 44 | 36 | 38 | 44, 8622 | 0 in 8 cells | 10; before the edit 0, by the end 8, of 8 |
| oc | Lw, with a kill | 2 | 45 | 2 and 38 | 37 | 42 | 44, 50999 | 0 in 2 cells | 7; before the edit 0, by the end 2, of 2 |
