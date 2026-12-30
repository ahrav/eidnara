# Seat h322: the tables (42 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 24 | 24 | 19 | 5 | 9 | 4 | 1 | 0 | 0 |
| oc | L: listed, Eidnara folds | 18 | 18 | 15 | 4 | 6 | 4 | 1 | 0 | 0 |
| all | | 42 | | 34 | | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: quote D2; search D3/T1; step-back T4/P3/B2; restart T1/P1; fork T1; plant-3 T2
- oc: quote D1; memory D1; step-back T2/P2/D2; restart T2/P1/B2; fork T1/P1; plant-3 T1

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 3× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 1× pwrite64 eidnara/context/store.db-wal; 1× fsync (resumed; its file stands in the line before)
- oc: 3× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 1× pwrite64 eidnara/context/store.db

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 24 cells, 115 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 17 / 19 | 0 / 24 / 48 | 24 / 24 / 24 | 24 / 24 / 24 |
| eidnara-memory-store | 0 / 19 / 19 | 0 / 48 / 48 | 3 / 24 / 24 | 3 / 24 / 24 |
| eidnara-artifacts | 0 / 19 / 19 | 0 / 48 / 48 | 24 / 24 / 24 | 24 / 24 / 24 |
| harness-store | 19 / 19 / 19 | 48 / 48 / 48 | 24 / 24 / 24 | 24 / 24 / 24 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 67** (19 of them at a kill). Files searched in them: 3752; bytes: 622720424.
Behind the edit and the harness's summary (48 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 48, le 48, lj 48, lp 48, ls 48, lt 48, l~newline 48.
Tool results in `block_identities` at `before-edit`, median over 24 cells: 10 under the fixed word, 0 under a digest of their bytes.

### oc, arm L (listed, Eidnara folds): 18 cells, 87 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 14 / 15 | 0 / 18 / 36 | 18 / 18 / 18 | 18 / 18 / 18 |
| eidnara-memory-store | 0 / 15 / 15 | 0 / 36 / 36 | 2 / 18 / 18 | 18 / 18 / 18 |
| eidnara-artifacts | 0 / 15 / 15 | 0 / 36 / 36 | 18 / 18 / 18 | 18 / 18 / 18 |
| harness-store | 15 / 15 / 15 | 36 / 36 / 36 | 18 / 18 / 18 | 18 / 18 / 18 |
| harness-other | 0 / 2 / 15 | 0 / 17 / 36 | 0 / 17 / 18 | 0 / 17 / 18 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 51** (15 of them at a kill). Files searched in them: 3835; bytes: 1780388000.
Behind the edit and the harness's summary (36 searches), the forms that a place of Eidnara's held, each with the number of searches: b# 2, ba 2, be 2, bj 2, bk 2, bm 2, bp 2, bq 2, bs 2, bt 2, l# 36, le 36, lj 36, lp 36, ls 36, lt 36, l~newline 36, l~space 19.
Tool results in `block_identities` at `before-edit`, median over 18 cells: 8 under the fixed word, 0 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 115 / 115 | 115 / 115 | 115 / 115 | 0 / 115 |
| oc | 87 / 87 | 87 / 87 | 87 / 87 | 0 / 87 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 5 (19) | 674 | 0 (19) | 0 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 5 | 44 | 1 and 35 | 22 | 30 | 44, 1982 | 0 in 5 cells | 13; before the edit 0, by the end 0, of 5 |
| pi | L, with a kill | 19 | 44 | 1 and 35 | 22 | 30 | 44, 1982 | 0 in 19 cells | 13; before the edit 0, by the end 0, of 19 |
| oc | L, no kill | 3 | 46 | 2 and 40 | 26 | 29 | 45, 8622 | 0 in 3 cells | 14; before the edit 0, by the end 3, of 3 |
| oc | L, with a kill | 15 | 46 | 2 and 40 | 26 | 29 | 45, 8622 | 0 in 15 cells | 14; before the edit 0, by the end 15, of 15 |
