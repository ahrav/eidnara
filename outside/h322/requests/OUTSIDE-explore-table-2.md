OUTSIDE explore: the bytes that stayed, table part 2 of 3 (the statement in OpenCode, and what the two harnesses' tables say)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322, the final run of 425 cells on `f06f3cc99`; the run, the kills and the search are described in `OUTSIDE-explore-table-1.md`, whose section 2 this continues. A cell of a table reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone, and `b` found a word that the model itself repeated.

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


## What the tables of both harnesses say

**Before the list's edit, nothing of a listed result stands in any place of Eidnara's, at a kill or in the day's own searches.** Pi: 0 of 613 searches with Eidnara folding, 0 of 58 with the wide window, 0 of 121 with the harness folding (213, 18 and 33 of them at a kill). OpenCode: 0 of 327, 0 of 34 and 0 of 90 (101, 10 and 26 at a kill). That is 0 of 1,243 searches, 401 of them at a kill, over 137,376 files and 22.8 GB read; not the long word, not either half of the split word, not the JSON value or the string beside escapes, not Pi's `details`, not the SHA-256 of a result, not UTF-16, hex or base64 of a word, and nothing of the failing listed `bash`. The places read: the kernel store and the memory store with their write-ahead logs as raw bytes and cell by cell, the artifact objects and their temporary files, the inspection copies, the run directory, the daemon's log of every lifetime, the plugin's log, the temporary directory, the project's directory, the configuration and cache directories. `block_identities` holds the fixed word for each listed result (median 11 a cell in Pi, 18 in OpenCode, where the fork's child counts again) and a digest for the others. The daemon's summarizer was shown a listed-only form before the edit in 0 of 421 cells with a listed tool.

**The control finds every form.** With nothing listed (arm U) the same search finds the long word, both halves of the split word with the line break between them, the JSON value and the escaped string in the memory store and in the artifact objects, and the SHA-256 of each result in the kernel store, in 4 of 4 searches before the edit in each harness (part 3, section 3).

**Three roads put a listed result into a place of Eidnara's, none of them a kill, and all three were known before this seat.** (1) The edit of the list, seat h298's finding (`OUTSIDE-explore-withheld-result-kept-off-the-list`): one typed turn with the tool off the list keeps every listed result that the session's window then shows, and listing the tool again takes nothing back. In this day that is the two results made behind the fork in Pi (median 2 of 10 a cell; a result 1 to 8 in 7 of 220 cells, those whose first fold a kill had cut short), and all ten in OpenCode (median 10 of 10; 124 of 125 cells), because the fork's child session begins unfolded. A kill that cuts a fold short therefore widens what a later edit of the list keeps; it keeps nothing by itself. (2) The harness's own summary by a model that repeats what it is shown, seat h235's finding and ticket #2361's work: with Eidnara folding, OpenCode's summary is kept as a message (memory store 118 of 118 searches behind it), and in one wide-window cell (`ov0011`, OpenCode's server ended inside the first fold) Eidnara's own `<session-history>` block carried all ten results in 3 later requests. Pi cancels a typed compaction in a session that Eidnara folds; with the harness folding (arm H), Pi's own summary and OpenCode's reached the memory store in 0 of 48 and 0 of 34 searches. (3) The model's own words: the turn's answer (ticket #2073's work), a later answer that quotes, the explicit memory write (`decisions.decision_payload`), and the search, whose query is kept as any call's arguments are.

**A daemon's kill never ended a turn.** In all 250 cells of the final run whose kills were of the daemon alone (`D` or `T`), every act of the day succeeded: the turn in flight went on while the rig started the daemon again (0.1 to 1.5 s later). A kill of the harness's process fails the act it falls into, and the session goes on from its file or its database.
