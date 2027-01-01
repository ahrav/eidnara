OUTSIDE explore: result table, part 1 (the runs)

## What I need

Nothing. This is the first part of an outside seat's result table for the lead. Part 2 (`OUTSIDE-explore-result-table-2.md`) holds what the runs say for and against the statement, the sentences of the documents, the bet's expectations and the limits.

## What I have

Seat h497 (explore, fields; O3.2). Host x86_64 (`uname -m`), 96 cores, 369 GiB; checkout, build tree and data roots on xfs over an NVMe device (`/dev/nvme0n1p1`), where a 4 KiB write with `oflag=dsync` takes 1.9 ms (2,000 in 3.80 s, twice). Release profile, `--all-features`. Each run starts the real handler on a data root of its own under the seat's scratch directory and drives `kernel.commit` in the test's process, as `crates/daemon/tests/workspace_lifecycle/references.rs` does. No gateway stands in front. A reference is a key of 13 bytes and two fields of 56 bytes together.

**Builds.** T: the tip `479679e536` with the seat's test file alone (runs `p1-`, `p2-held-landed-run1`). B: the branch `eid-outside/eid-1/outside-h497-fields` at `95c4e12492`, whose product code holds the prototype behind a switch that is off unless a test turns it on (runs `f-`; `landed` and `none` there are the tip's rule on that build). The runs `p3-`, `p3b-`, `p3c-`, `p3d-`, `p3e-` and `r-` are of the prototype's earlier forms (`e925c36c3f`, `deb821b1b0` and two states between them).

**The one command**, with the test's name and the rule by the environment:

`H497_ARM=<landed|none|debt> H497_N=1000 [H497_PERIOD_MS=20] cargo test --release --locked -p daemon --all-features --test workspace_lifecycle <test> -- --ignored --nocapture --test-threads=1`

`landed`: one truncating checkpoint inside each overwriting request. `none`: that checkpoint refused by the suite's hook, so the commit alone is timed. `debt`: the prototype. Each row of a run begins `h497`; the files are `~/research/outside/<run>.tsv`.

**A. The operations in turn** (`h497_the_operations_in_turn`; 1,000 keys through one route, each answer awaited; milliseconds a call at the median, and the sum of the 1,000 calls; two runs of build B, and the tip's build T beside them):

| operation | landed, B | landed, T (two runs) | none, B | debt 20 ms, B | debt 100 ms, B |
| --- | --- | --- | --- | --- | --- |
| first hand-in | 3.51, 3.49; 3.96 s, 3.92 s | 3.50, 3.50; 3.96 s, 3.95 s | 3.49, 3.49; 3.94 s, 3.95 s | 3.47, 3.51; 3.96 s, 3.96 s | 3.49, 3.50; 3.93 s, 3.95 s |
| hand-in over an earlier one | 11.38, 11.62; 11.27 s, 11.46 s | 11.60, 11.63; 11.46 s, 11.52 s | 4.02, 4.02; 4.76 s, 4.76 s | 4.63, 4.58; 6.11 s, 6.08 s | 4.61, 4.58; 5.44 s, 5.45 s |
| the same, second round | 11.37, 11.71; 11.20 s, 11.53 s | 11.66, 11.75; 11.50 s, 11.62 s | 4.06, 4.01; 4.87 s, 4.80 s | 4.59, 4.59; 6.11 s, 6.16 s | 4.59, 4.59; 5.53 s, 5.49 s |
| sent again as it stands | 1.54, 1.55; 1.78 s, 1.76 s | 1.57, 1.59; 1.82 s, 1.84 s | 1.55, 1.56; 1.76 s, 1.77 s | 1.58, 1.60; 1.81 s, 1.84 s | 1.59, 1.58; 1.84 s, 1.83 s |
| retirement | 8.93, 8.99; 8.76 s, 8.83 s | 9.09, 9.13; 8.92 s, 8.98 s | 2.38, 2.30; 2.74 s, 2.69 s | 3.11, 3.12; 4.04 s, 4.05 s | 3.16, 3.17; 3.56 s, 3.57 s |

Checkpoints in the 1,000 calls of a hand-in over an earlier one, of its second round and of a retirement: landed 1,000, 1,000, 1,000; debt 20 ms 167 and 168, 167 and 168, 125 and 125 (all or all but one of each phase inside a request); debt 100 ms 48 and 48, 49 and 49, 31 and 31. The 95th percentiles, two runs each, of a first hand-in, a hand-in over an earlier one, its second round, a hand-in sent again and a retirement: landed 9.0 and 9.0, 12.1 and 12.3, 12.1 and 12.3, 2.7 and 2.7, 9.7 and 9.7 ms; none 9.1 and 9.4, 14.1 and 14.1, 15.6 and 15.2, 2.6 and 2.6, 4.0 and 4.0; debt 20 ms 9.1 and 9.2, 12.9 and 12.9, 13.1 and 13.2, 2.6 and 2.7, 9.3 and 9.3; debt 100 ms 9.0 and 8.8, 13.1 and 13.6, 13.5 and 13.0, 2.7 and 2.7, 5.0 and 4.8. Same build against itself: every median within 3 percent.

**A2. The same at 10,000 keys** (the build of `a3b5d832aa`, whose product code is that of build B; one run of each rule; the median in milliseconds and the sum of the 10,000 calls):

| operation | landed | none | debt 100 ms |
| --- | --- | --- | --- |
| first hand-in | 3.55; 42.1 s | 3.60; 42.6 s | 3.64; 43.2 s |
| hand-in over an earlier one | 11.43; 112.6 s | 4.01; 49.0 s | 4.54; 55.5 s |
| the same, second round | 11.47; 113.3 s | 3.94; 48.3 s | 4.48; 54.8 s |
| sent again as it stands | 1.49; 17.4 s | 1.49; 17.3 s | 1.48; 17.3 s |
| retirement | 8.89; 87.4 s | 2.29; 27.2 s | 3.11; 35.5 s |

Checkpoints: landed 10,000 in each overwriting phase; the debt 478, 472 and 298, with the text standing 66 ms at the median, 108 ms at the 95th percentile and 205 to 208 ms at the most behind its answer. The store's file held 388.6 MB at the end of each run, 38.9 KB a key for its five operations.

**B. The debt at its periods** (build B; one run at 5 and at 500 ms, two at 20 and 100; "stood" is the time from a call's answer to the end of the checkpoint that paid its debt, over the 1,000 calls of a hand-in over an earlier one):

| period | sum of 1,000 hand-ins over | sum of 1,000 retirements | checkpoints (over; retire) | stood: median, 95th, largest |
| --- | --- | --- | --- | --- |
| 5 ms | 11.42 s | 5.61 s | 1,000; 425 | 0, 0, 0 (each request stands alone and pays at once) |
| 20 ms | 6.11 s, 6.08 s | 4.04 s, 4.05 s | 167, 168; 125, 125 | 20 ms, 31 ms, 35 and 46 ms |
| 100 ms | 5.44 s, 5.45 s | 3.56 s, 3.57 s | 48, 48; 31, 31 | 65 ms, 109 ms, 212 and 208 ms |
| 500 ms | 4.92 s | 2.93 s | 11; 6 | 267 ms, 514 ms, 1,010 ms |
| landed | 11.27 s, 11.46 s | 8.76 s, 8.83 s | 1,000; 1,000 | none |

**C. Single changes** (`h497_changes_far_apart`; 200 hand-ins over earlier ones, each 60 ms behind the last answer; build B, two runs): landed 11.57 and 11.75 ms at the median, 200 checkpoints; debt 20 ms 11.81 and 11.73 ms, 200 checkpoints, all inside their requests, stood 0.

**D. What an operation leaves** (`h497_what_an_operation_leaves`; build T, and the build of the prototype's first form with the rule off; 1,000 calls each; bytes of pages in use per call, read behind a checkpoint the test runs between the phases): first hand-in 8,196 and 8,192; hand-in over an earlier one 12,009 and 12,018; second round 12,005 and 12,014; sent again as it stands 1,323 and 1,348; retirement 5,083 and 5,030. Rows per call: first `decisions` 1, `object_registry` 1, `admission_decisions` 1, `change_event` 2, `outbox` 2, `commit_log` 1, `operation_receipts` 1; over the same with `change_event` 4 and `outbox` 4; again `commit_log` 1, `operation_receipts` 1; retire `change_event` 2, `outbox` 2, `commit_log` 1, `operation_receipts` 1. By `dbstat` (the second of the two runs), of a hand-in over an earlier one: `outbox` 4,108 and indexes 184; `change_event` 3,289 and 766; `decisions` 512 and 470; `admission_decisions` 340 and 426; `object_registry` 209 and 417; `operation_receipts` 410 and 278; `commit_log` 340 and 266.

**E. A key's history** (`h497_a_keys_history`; one key handed in 10,000 times, each above the last; build T, one run of each rule; median of a call in milliseconds by the number of stored revisions):

| rule | 1 to 10 | 11 to 100 | 101 to 1,000 | 1,001 to 10,000 | sum of the last 9,000 |
| --- | --- | --- | --- | --- | --- |
| none | 3.84 | 3.54 | 3.82 | 3.97 | 40.7 s |
| landed | 10.70 | 10.41 | 10.97 | 11.01 | 100.3 s |

The look-ups were not counted by a run. By the code of `Row::newest` in `reference.rs` a key of n stored revisions costs 2 floor(log2(n + 1)) + 1 look-ups of a row by its id: 3 at one revision, 13 at 100, 27 at 10,000.

**F. Other writes ahead in the log** (`h497_other_writes_ahead_in_the_log`; a hand-in over an earlier one behind 0, 8, 64 and 512 commits of another caller's memories, 30 calls each; build T, one run): landed 10.45, 9.98, 10.76 and 12.09 ms at the median with 0, 1.7, 4.3 and 4.3 MB in the log ahead; none 3.84, 3.38, 3.90 and 4.23 ms.

**G. A reader on the log** (`h497_a_reader_holds_the_log`; a second connection stands on a snapshot; landed: four runs, on build T, on the builds of `e925c36c3f` and `deb821b1b0` with the rule off, and on build B; debt 20 ms with a wait of 25 ms for a reader and the reader held 5 s: build B, two runs):

| step | landed | debt |
| --- | --- | --- |
| hand-in over `ledger-0`, reader held | 5,011.3, 5,011.2, 5,010.8 and 5,011.1 ms, `done` | 6.1 and 6.0 ms, `done` |
| another caller's memory 100 ms behind it | 4,915.0, 4,914.9, 4,915.1 and 4,914.5 ms | 20.6 and 20.6 ms |
| retirement of `ledger-1`, reader held | 5,008.5, 5,007.6, 5,008.1 and 5,007.6 ms, `done` | 3.3 and 3.0 ms, `done` |
| the reader has stood 5 s | | 18 checkpoints run, 17 held back, 1 of 3 debts paid |
| `lanternquay` (overwritten) and `cobaltmooring` (retired), behind the reader's end, nothing written | in `kernel.sqlite`, the second in `kernel.sqlite-wal` too, at 0, 1, 2 and 5 s in each run and at 30 s in the three that waited so long | as landed at 0 s; in no file at 1, 2 and 5 s |
| then one memory written | both still stand | |
| then other callers' memories until both are gone (the third landed run) | after 20: the first gone, the second in the log alone; after 30: neither | |
| then a hand-in over `ledger-2`, no reader | 9.6, 9.5, 10.4 and 9.6 ms; none of the three words in any file | 8.9 and 9.1 ms; none in any file |

**G2. A reader of the product's own** (`h497_pages_meanwhile`; 20,000 references in the store; matching pages of `kernel.read` over the domain, one behind the other on a second route of the principal, while the host hands in over 300 references; the product code of `a3b5d832aa`; two runs of landed and of the debt at 100 ms, one of none; milliseconds):

| rule | hand-in over, alone: median | beside the pages: median; 95th; largest | sum of the 300 beside the pages (alone) | a page: median |
| --- | --- | --- | --- | --- |
| landed | 11.64, 11.77 | 31.07, 31.40; 45.9, 46.0; 65.6, 65.6 | 11.02 s, 11.31 s (3.46 s, 3.50 s) | 11.2, 10.7 |
| debt 100 ms | 4.60, 4.47 | 4.88, 4.63; 6.5, 6.5; 81, 73 | 1.95 s, 1.88 s (1.68 s, 1.65 s) | 15.2, 12.0 |
| none | 4.11 | 4.87; 5.5; 62.5 | 1.54 s (1.52 s) | 15.5 |

At 2,000 references (one run, landed): a page 2.4 ms, a hand-in over an earlier one beside the pages 15.1 ms, alone 11.6 ms. At 131,072 references (one run of each, 200 hand-ins): landed, a page 9.3 ms and a hand-in beside the pages 38.5 ms at the median (95th 45.6; the 200 calls 7.12 s), alone 11.5 ms (2.28 s); debt 100 ms, a page 12.4 ms and a hand-in beside the pages 4.7 ms (95th 6.2; 1.21 s), alone 4.5 ms (1.11 s).

What the debt leaves standing beside those pages (20,000 references, 300 changes, one run of each setting; the checkpoints of the phase, those of them held back, and how long an earlier text stood behind its answer at the median, the 95th percentile and the most, with the same phase without pages in brackets): period 100 ms and 25 ms of wait for a reader: 17, 8; 176, 429 and 503 ms (68, 125, 207). Period 20 ms and 25 ms: 45, 21; 80, 207 and 281 ms (21, 32, 48). Period 100 ms and 60 ms: 15, 5; 127, 570 and 638 ms (66, 108, 207). Period 20 ms and 60 ms: 41, 18; 123, 319 and 454 ms (22, 33, 49). Every debt was paid once the pages ended.

**H. A second writer meanwhile** (`h497_a_second_writer_meanwhile`; another caller writes memories one behind the other while the host hands in over 1,000 references; the sum of the host's 1,000 calls): landed 17.2, 16.1, 17.0, 17.9 and 18.0 s (builds T and B and two earlier forms' builds); none 8.4, 9.0, 9.2, 8.1 and 10.7 s; debt on build B 8.6 and 9.8 s, on the earlier forms 9.2 to 11.5 s (eight runs). The other caller's memory: median 3.87 to 3.97 ms under landed, 3.89 to 4.05 under the debt, 3.37 to 3.49 under none; largest single wait 477 to 787 ms, 225 to 612 ms and 298 to 484 ms. Alone it takes 3.3 to 3.5 ms with a largest wait of 12 to 15 ms.

**I. The forms that did not hold** (records `p3-`, `p3b-`, `p3c-`): a thread as the only payer, with no wait or 25 ms of wait for a reader: the text stood 85 to 185 ms at the median at periods of 5, 20 and 100 ms alike, with 0 checkpoints held back where they were counted; a request that pays at the period beside a thread that pays at the same moment: 0 to 2 of a phase's 30 to 160 checkpoints ran in a request, and the text stood 43 to 106 ms at the median at periods of 5 to 100 ms.

**J. The gates at the seat's head** stand in part 2, with the commit they were run on.
