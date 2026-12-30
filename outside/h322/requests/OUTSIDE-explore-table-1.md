OUTSIDE explore: the bytes that stayed, table part 1 of 3 (the run, the kills, and the statement in Pi)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322 (explore, system), host x86_64 (`uname -m`), 96 cores. The default branch at `f06f3cc99` (read 08:10 UTC on 30 December 2026), built here with `cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, `bun install --frozen-lockfile` and the builds of `packages/shm-native`, `packages/opencode-plugin` and `packages/pi-plugin`, under Bun 1.3.14 and Node 24.24.0. The rig stands on the branch `eid-outside/eid-1/outside-h322-system` under `outside/h322/rig/` (`lib.ts`, `day-pi.ts`, `day-oc.ts`, `table.ts`, `run-batch.sh`) and runs the repository's own e2e classes: the direct-host fixture as the daemon, the pinned Pi 1.10.0 through `PiRpcClient`, OpenCode 1.19.6 through `RustTestHarness`, and the scripted provider, which is also the recording proxy.

**One cell** is one day in one harness, under `env -i` with `HOME`, `TMPDIR` and the XDG directories inside the cell's own directory. Its acts in order: eight results of the listed tool `probe`; three of an unlisted tool; a listed `bash` that prints and fails; a quiet turn; a search of the disk (`planted`); eleven long turns to a fold; an answer that quotes three results; an explicit memory write that quotes three; an `eidnara_search` that quotes two; a restart of daemon and harness; a fork; two more results (9 and 10); a search of the disk (`before-edit`); the tool taken off the list for one typed turn and put back; a search (`before-compact`); the harness's own compaction; eleven long turns to a last fold; a search (`end`). Each result's text holds a long word (`lp`), a word split over a line break (`ls`, `lt`), a JSON line with a value (`lj`) and a string beside escapes (`le`), and four words that later acts repeat (`la`, `lq`, `lm`, `lk`); Pi's tool also returns `details` (`ld`). Every word carries the cell's own six characters.

**A kill** ends one process with SIGKILL; the rig searches the cell's directory as the kill left it, starts the process again on the same data, and the day goes on. `D`: the daemon runs under `strace -f -e inject=<call>:signal=SIGKILL:when=<n>` and dies at the entry of the n-th `pwrite64`, `write`, `fdatasync`/`fsync` or rename of one of its threads; strace's record names the call and its file. A second `D` is for the daemon that is started again, so it falls into that start. `T`: the daemon at the k-th end of a tool, at the k-th request that reaches the provider, or some milliseconds behind the k-th typed line. `P`: the harness's process (Pi, or `opencode serve`; the plugin runs inside it) at the same instants. `B`: both at one instant.

**The search** reads every file below the cell's directory as raw bytes (a write-ahead log and a freed page as they stand), inflates what inflates, reads every cell of every SQLite file from a copy, and looks for every word of the cell, for the SHA-256 of each result's text (hex and raw), for UTF-16, hex and base64 of sentinel words, and for the two halves of the split word with a line break, `\n`, `\\n`, a space or nothing between them. Package trees (`node_modules`, the npm and Bun caches) are left out, except in three OpenCode cells that read them too (two of the final run with a kill each, 11,273 files a search; one of run 1, 77,196 files) and found no word there.

**Three runs of the whole.** Run 1 (120 cells, 108 kills, the first order of the day), run 2 (405 cells, 404 kill instants) and the final run (425 cells, 423 kill instants), whose tables these are. The count that the statement rests on is the same in each: before the list's edit, a place of Eidnara's held a form that stands in a listed result alone in 0 of 205, 0 of 1,184 and 0 of 1,243 searches (102, 382 and 401 of them at a kill). All tables: `outside/h322/tables/` on the branch; every cell's report: `outside/h322/records/`.

**Limits.** The daemon is the direct-host fixture in release profile, not `eidnara-host` from a payload: its summarizer is the fixture's deterministic one (it repeats what it is shown), no model child runs, and its query route keeps no search index file, so no kill fell inside an index's write. The harness's summary is by a scripted model that repeats every made-up word it is shown. One run a cell; the instants are chosen by call counts and events, not by a reading of the code, and strace counts calls by thread. SIGKILL leaves the page cache whole (no power cut) and makes no core file. The gateway was not run: it is not on the road of a tool's result.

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

