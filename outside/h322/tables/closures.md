# Seat h322: the tables (32 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 32 | 32 | 30 | 6 | 7 | 5 | 0 | 6 | 6 |
| all | | 32 | | 30 | | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: plant-1 T1/P1; plant-2 T1/P1; plain D1; fail-bash D1/T1; quiet T1/P1; fold F3/M3/D3/T2/P1; quote P1; search D1/T1; last-fold F3/M3
- oc: 

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 2× fsync (resumed; its file stands in the line before); 1× pwrite64 eidnara/context/store.db-wal; 1× pwrite64 (resumed; its file stands in the line before); 1× pwrite64 eidnara/context/kernel/kernel.sqlite-wal; 1× fsync eidnara/context/store.db-wal
- oc: 

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 32 cells, 170 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 30 | 0 / 32 / 64 | 32 / 32 / 32 | 44 / 44 / 44 |
| eidnara-memory-store | 0 / 28 / 30 | 0 / 64 / 64 | 0 / 32 / 32 | 0 / 44 / 44 |
| eidnara-artifacts | 0 / 28 / 30 | 0 / 63 / 64 | 32 / 32 / 32 | 44 / 44 / 44 |
| harness-store | 30 / 30 / 30 | 64 / 64 / 64 | 32 / 32 / 32 | 44 / 44 / 44 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 94** (30 of them at a kill). Files searched in them: 5015; bytes: 891872876.
Behind the edit and the harness's summary (76 searches), the forms that a place of Eidnara's held, each with the number of searches: ba 20, be 20, bj 20, bk 20, bm 20, bp 20, bq 20, bs 20, bt 20, l# 76, le 76, lj 76, lp 76, ls 76, lt 76, l~newline 16.
Tool results in `block_identities` at `before-edit`, median over 32 cells: 11 under the fixed word, 7 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 170 / 170 | 170 / 170 | 170 / 170 | 0 / 170 |
| oc | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 8 (30) | 10078 | 0 (30) | 0 |
| pi | `<data root>/eidnara/model_execution/runs/model_execution-pi-<hex>-<pid>-<time>-<hex>/pi-model_execution-extension.mjs` | 7 (30) | 13697 | 0 (30) | 12 |
| pi | `<data root>/eidnara/model_execution/runs/model_execution-pi-<hex>-<pid>-<time>-<hex>/system-prompt.txt` | 7 (30) | 72479 | 0 (30) | 12 |
| pi | `<data root>/eidnara/model_execution/<n>-<hex>` | 7 (30) | 175 | 0 (30) | 12 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 2 | 43 | 1 and 37 | 24 | 26 | 43, 1976 | 0 in 2 cells | 0; before the edit 0, by the end 0, of 2 |
| pi | L, with a kill | 30 | 43 | 1 and 37 | 25 | 30 | 43, 2270 | 0 in 30 cells | 0; before the edit 0, by the end 0, of 30 |
