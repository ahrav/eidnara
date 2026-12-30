# Seat h322: the tables (78 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call | W: the portable contract's gateway |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 78 | 78 | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 64 |
| all | | 78 | | 64 | | | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: gateway W64
- oc: 

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 
- oc: 

The call that a W kill by strace stood at (the gateway's write that the signal took), by what it wrote to:

- 29× write to descriptor 4 (anon_inode:[eventfd]); 6× write to descriptor 1 (socket:); 1× write to descriptor 16 (anon_inode:[eventfd]); 1× write to descriptor ? (resumed)

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 78 cells, 376 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 64 / 64 | 0 / 78 / 156 | 78 / 78 / 78 | 78 / 78 / 78 |
| eidnara-memory-store | 0 / 64 / 64 | 0 / 156 / 156 | 0 / 78 / 78 | 0 / 78 / 78 |
| eidnara-artifacts | 0 / 64 / 64 | 0 / 156 / 156 | 78 / 78 / 78 | 78 / 78 / 78 |
| harness-store | 64 / 64 / 64 | 156 / 156 / 156 | 78 / 78 / 78 | 78 / 78 / 78 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 220** (64 of them at a kill). Files searched in them: 12661; bytes: 2158476054.
Behind the edit and the harness's summary (156 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 156, le 156, lj 156, lp 156, ls 156, lt 156.
Tool results in `block_identities` at `before-edit`, median over 78 cells: 11 under the fixed word, 7 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 376 / 376 | 376 / 376 | 376 / 376 | 0 / 376 |
| oc | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `host-logs/gateway.3.log` | 23 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.4.log` | 22 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.5.log` | 21 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.6.log` | 20 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.7.log` | 19 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.8.log` | 18 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.9.log` | 17 (64) | 720 | 2 (41) | 4 |
| pi | `host-logs/gateway.10.log` | 16 (64) | 726 | 2 (41) | 4 |
| pi | `host-logs/gateway.11.log` | 15 (64) | 727 | 2 (41) | 4 |
| pi | `host-logs/gateway.12.log` | 14 (64) | 728 | 2 (41) | 4 |
| pi | `host-logs/gateway.13.log` | 12 (64) | 722 | 2 (41) | 4 |
| pi | `host-logs/gateway.14.log` | 11 (64) | 698 | 1 (41) | 2 |
| pi | `host-logs/gateway.15.log` | 10 (64) | 700 | 1 (41) | 2 |
| pi | `host-logs/gateway.16.log` | 9 (64) | 698 | 1 (41) | 2 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 37 | 43 | 1 and 34 | 18 | 25 | 43, 1983 | 0 in 37 cells | 14; before the edit 0, by the end 0, of 37 |
| pi | L, with a kill | 41 | 43 | 1 and 34 | 18 | 25 | 43, 1983 | 0 in 41 cells | 14; before the edit 0, by the end 0, of 41 |
