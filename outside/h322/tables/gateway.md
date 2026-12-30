# Seat h322: the tables (147 cells)

## 1. The cells and the kills

| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call | W: the portable contract's gateway |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L: listed, Eidnara folds | 145 | 145 | 202 | 1 | 1 | 0 | 0 | 0 | 0 | 200 |
| pi | H: listed, the harness folds | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| all | | 147 | | 204 | | | | | | | |

The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):

- pi: plain D1; search T1; gateway W202
- oc: 

The call that a D kill stood at (strace's record of the call that the signal took), by its file:

- pi: 1× pwrite64 (resumed; its file stands in the line before)
- oc: 

The call that a W kill by strace stood at (the gateway's write that the signal took), by what it wrote to:

- 107× write to descriptor 4 (anon_inode:[eventfd]); 22× write to descriptor 16 (anon_inode:[eventfd]); 22× write to descriptor 1 (socket:); 15× write to descriptor ? (resumed)

## 2. The statement: a listed tool's result in a place, by the time of the search

A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.

### pi, arm L (listed, Eidnara folds): 145 cells, 782 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 201 / 202 | 0 / 145 / 290 | 145 / 145 / 145 | 145 / 145 / 145 |
| eidnara-memory-store | 0 / 202 / 202 | 0 / 290 / 290 | 0 / 145 / 145 | 0 / 145 / 145 |
| eidnara-artifacts | 0 / 202 / 202 | 0 / 290 / 290 | 145 / 145 / 145 | 145 / 145 / 145 |
| harness-store | 202 / 202 / 202 | 290 / 290 / 290 | 145 / 145 / 145 | 145 / 145 / 145 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 492** (202 of them at a kill). Files searched in them: 28804; bytes: 5003486001.
Behind the edit and the harness's summary (290 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 290, le 290, lj 290, lp 290, ls 290, lt 290.
Tool results in `block_identities` at `before-edit`, median over 145 cells: 11 under the fixed word, 7 under a digest of their bytes.

### pi, arm H (listed, the harness folds): 2 cells, 10 searches

| place | at a kill, before the edit | the day's searches before the edit | behind the edit (and kills there) | behind the harness's summary (and kills there), and the end |
| --- | --- | --- | --- | --- |
| eidnara-kernel-store | 0 / 2 / 2 | 0 / 2 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| eidnara-memory-store | 0 / 2 / 2 | 0 / 4 / 4 | 0 / 2 / 2 | 0 / 2 / 2 |
| eidnara-artifacts | 0 / 2 / 2 | 0 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |
| harness-store | 2 / 2 / 2 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 |

In no search of this arm did these places hold a listed-only form or a repeated word: eidnara-other-store, eidnara-data-other, daemon-log, plugin-log, eidnara-temp, project-eidnara-dir, tmp-or-other, workdir, config-or-cache, harness-other.

Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **0 of 6** (2 of them at a kill). Files searched in them: 338; bytes: 54083605.
Behind the edit and the harness's summary (4 searches), the forms that a place of Eidnara's held, each with the number of searches: l# 4, le 4, lj 4, lp 4, ls 4, lt 4.
Tool results in `block_identities` at `before-edit`, median over 2 cells: 0 under the fixed word, 0 under a digest of their bytes.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 792 / 792 | 792 / 792 | 792 / 792 | 0 / 792 |
| oc | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `host-logs/gateway.3.log` | 68 (204) | 622 | 4 (130) | 8 |
| pi | `host-logs/gateway.4.log` | 64 (204) | 593 | 4 (130) | 8 |
| pi | `host-logs/gateway.5.log` | 60 (204) | 618 | 4 (130) | 8 |
| pi | `host-logs/gateway.6.log` | 57 (204) | 191 | 3 (130) | 6 |
| pi | `host-logs/gateway.7.log` | 54 (204) | 307 | 3 (130) | 6 |
| pi | `host-logs/gateway.8.log` | 51 (204) | 191 | 3 (130) | 6 |
| pi | `host-logs/gateway.9.log` | 48 (204) | 507 | 3 (130) | 6 |
| pi | `host-logs/gateway.10.log` | 45 (204) | 310 | 3 (130) | 6 |
| pi | `host-logs/gateway.11.log` | 42 (204) | 412 | 3 (130) | 6 |
| pi | `host-logs/gateway.12.log` | 39 (204) | 310 | 3 (130) | 6 |
| pi | `host-logs/gateway.13.log` | 36 (204) | 193 | 3 (130) | 6 |
| pi | `host-logs/gateway.14.log` | 33 (204) | 193 | 3 (130) | 6 |
| pi | `host-logs/gateway.15.log` | 30 (204) | 310 | 3 (130) | 6 |
| pi | `host-logs/gateway.16.log` | 27 (204) | 310 | 3 (130) | 6 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 17 | 43 | 1 and 34 | 18 | 25 | 43, 1983 | 0 in 17 cells | 14; before the edit 0, by the end 0, of 17 |
| pi | L, with a kill | 128 | 43 | 1 and 34 | 18 | 25 | 43, 1983 | 0 in 128 cells | 14; before the edit 0, by the end 0, of 128 |
| pi | H, with a kill | 2 | 59 | 1 and 58 | 57 | 57 | 39, 17 | 0 in 2 cells | 0; before the edit 0, by the end 0, of 2 |
