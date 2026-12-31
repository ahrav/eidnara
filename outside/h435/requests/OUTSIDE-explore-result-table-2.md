OUTSIDE explore: the result table of seat h435, part 2 of 3: the prototype's own commands, what a data root each costs at 1, 4, 16 and 64 workspaces, the first answer behind a start, the rows a delete leaves, `reach`, and the bet's expectations against what the runs showed

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat, host and build as in part 1 (`OUTSIDE-explore-result-table`): x86_64, xfs on one NVMe device, default branch at `9946d526c0`, payload-manifest digest `b911c35f...`. Records under `outside/h435/runs/` on the branch `eid-outside/eid-1/outside-h435-fields`. MB and GB are 10^6 and 10^9 bytes.

**Table 4: the prototype's commands** (`rig/ws.sh`, walked by `rig/wswalk.sh z1 10000` on cores 0 to 23 with the host otherwise idle; B and A as in part 1, each in `<base>/live/<24 hex digits>`).

| command | what it printed | time |
| --- | --- | --- |
| `ws.sh <base> create ws-b` | `{"act":"create","workspace":"ws-b","root":"d52c8ea1b2feb9ec5e6f0faf","done":true,"state":"live"}` | 2,544 ms |
| `ws.sh <base> create ws-a` | `{"act":"create","workspace":"ws-a","root":"4e4ff552714927533f6f6b90","done":true,"state":"live"}` | 2,562 ms |
| 10,000 `gateway --seed` under A's root, eight writers | 10,000 written, 0 failed, 0 sent again | 107.0 s |
| `ws.sh <base> digest ws-a` | `{"act":"digest","workspace":"ws-a","root":"4e4f...","done":true,"files":20019,"bytes":306097990,"digest":"4939ff1648b2e324..."}` | 1,268 ms |
| `ws.sh <base> archive ws-a` | `{"act":"archive","workspace":"ws-a","root":"4e4f...","done":true,"state":"archived","bytes":280817016}` | 428 ms |
| `ws.sh <base> list` | `{"workspace":"ws-a","root":"4e4f...","state":"archived","bytes":280817016}` and `{"workspace":"ws-b","root":"d52c...","state":"live","bytes":15540148}` | 205 ms |
| `ws.sh <base> restore ws-a` | `{"act":"restore","workspace":"ws-a","root":"4e4f...","done":true,"state":"live"}` | 354 ms |
| `ws.sh <base> transfer ws-a <other-base>` | `{"act":"transfer","workspace":"ws-a","root":"4e4f...","done":true,"bytes":280817344,"files":20012,"digest":"97cc2832d8a776c9..."}` (the copy is compared with the stopped source file by file before the line is printed) | 3,248 ms |
| `ws.sh <other-base> host ws-a start ...`, then A's fifty questions there | 50 results, sha256 `24b67b04e4d5...`, the same as at the source | 2,523 ms |
| `ws.sh <base> delete ws-a` | `{"act":"delete","workspace":"ws-a","root":"4e4f...","done":true,"state":"gone"}` | 1,041 ms |

`ws.sh <base> digest ws-b` gave `9edae59da1bc6113...` at the first idle look, before and behind B's asking, and `c29081e70bb28089...` in all twelve looks after it (B's own log moved once, some seconds behind its first asking): at the second idle look, and with A written, archived, restored, transferred and deleted, each before and behind B's own asking (`runs/wswalk-z1/digests.jsonl`; 419 files, 15,540,148 bytes each time). B's Find as `pat` took 0.87, 0.85, 0.80, 0.87, 0.85, 0.74 and 0.83 ms in those states. The walk at 300 records (`wswalk-t1`): archive 253 ms, restore 351 ms, transfer 712 ms for 13.4 MB in 612 files, delete 275 ms.

**Table 5: what W workspaces cost** (`rig/cost.sh shared W`, `rig/cost.sh each W`, cores 48 to 95; 150 records a workspace; two rounds, of which the table holds the first; three askings of workspace 0's fifty questions).

| W | layout | daemons | resident, sum | threads | descriptors | CPU ticks in 30 idle s | disk | without the payload's copy | first start, ms | later start, ms | Find v1, ms | Find v2 as `pat`, ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | shared | 1 | 157 MB | 8 | 210 | 3 | 717 MB | 12.1 MB | 3,263 | 466 | 0.78, 0.83, 0.79 | 0.83, 0.89, 0.87 |
| 1 | each | 1 | 157 MB | 8 | 210 | 3 | 718 MB | 13.0 MB | 3,320 | 473 | 0.80, 0.78, 0.79 | 0.85, 0.89, 0.82 |
| 4 | shared | 1 | 153 MB | 8 | 287 | 8 | 738 MB | 32.9 MB | 2,757 | 347 | 0.77, 0.79, 0.78 | 1.00, 1.03, 1.01 |
| 4 | each | 4 | 584 MB | 32 | 834 | 14 | 2.87 GB | 51.4 MB | 2,524 to 2,537 | 346 to 347 | 0.75, 0.85, 0.80 | 0.83, 0.84, 0.85 |
| 16 | shared | 1 | 166 MB | 10 | 288 | 25 | 809 MB | 103.7 MB | 2,545 | 347 | 0.84, 0.81, 0.79 | 1.55, 1.62, 1.62 |
| 16 | each | 16 | 2.28 GB | 134 | 3,338 | 51 | 11.5 GB | 202.6 MB | 2,523 to 2,548 | 346 to 348 | 0.80, 0.76, 0.76 | 0.84, 0.84, 0.87 |
| 64 | shared | 1 | 181 MB | 9 | 288 | 95 | 989 MB | 284.3 MB | 2,553 | 550 | 0.81, 0.83, 0.77 | 4.47, 4.46, 4.53 |
| 64 | each | 64 | 9.11 GB | 547 | 13,368 | 189 | 45.9 GB | 806.5 MB | 2,525 to 3,581, mean 2,823 | 346 to 348 | 0.77, 0.86, 0.86 | 0.85, 0.85, 0.88 |

The second round (`runs/cost-*-r2`), shared and each at 1, 4, 16 and 64 workspaces: resident 159 and 143 MB, 142 and 596 MB, 174 MB and 2.29 GB, 171 MB and 9.19 GB; threads 8 and 8, 8 and 32, 9 and 137, 8 and 549; ticks 3 and 3, 9 and 15, 25 and 51, 99 and 190; Find as `pat` 0.76 to 0.78 and 0.82 to 0.85 ms, 1.01 to 1.03 and 0.84 to 0.86, 1.55 to 1.57 and 0.84 to 0.85, 4.33 to 4.36 and 0.81 to 0.84.

A root that was started and holds nothing: 706,919,887 bytes, 1,776,658 of them outside `eidnara/lifecycle/generations`. Each root holds its own copy of the payload (the model file's link count is 1; `du` of two roots is twice one). A generation that I placed in a fresh root as hard links to another root's (`cp -al`, directories at mode 700) was replaced by a copy at the start (2,525 ms; link count 1 again; the root 706.9 MB); with the directories at mode 755 the start was refused: "eidnara-host: refusing insecure managed namespace directory at .../eidnara/lifecycle: wrong type, owner, mode, or link count". A daemon's resident memory among the 64: 134 to 153 MB.

**Table 6: B's first complete Find behind a start** (`rig/startprobe.sh`: `eidnara-host start`, then one gateway, a Bind, and one Find every 25 ms until `complete`; three starts a root; the file in the page cache but where a row says otherwise).

| root | `kernel.sqlite` | `start` returned after | first `complete` after that | answers before it |
| --- | --- | --- | --- | --- |
| shared, A deleted (x1) | 361.5 MB | 347, 347, 347 ms | 300.2, 299.2, 286.4 ms | 11, 11, 10 times `unavailable` |
| shared, A deleted (x2) | 361.6 MB | 347, 347, 346 ms | 285.9, 287.9, 286.2 ms | 10, 10, 10 times `unavailable` |
| the x2 file behind `VACUUM` | 303.0 MB | 346, 346, 346 ms | 246.7, 247.7, 246.2 ms | 9, 9, 9 times `unavailable` |
| B's own root (x1) | 7.5 MB | 347, 346, 347 ms | 12.1, 12.1, 12.2 ms | none |
| B's own root (x2) | 7.5 MB | 346, 346, 347 ms | 12.8, 12.1, 12.4 ms | none |
| shared, A holds 10,000 (`cold2-k1`), warm | 279.9 MB | 346 ms each | 246.8, 237.1, 246.3 ms | 9, 8, 9 |
| the same, the store's file out of the page cache | 279.9 MB | 346 ms each | 333.1, 365.1, 325.0 ms | 12, 13, 12 |
| shared, A deleted (`cold2-k1`), warm | 361.6 MB | 346 ms each | 299.6, 301.1, 305.4 ms | 11, 11, 11 |
| the same, out of the cache | 361.6 MB | 346 ms each | 392.9, 402.0, 391.2 ms | 14, 15, 14 |
| B's own root (`cold2-k1`), warm and out of the cache | 7.5 MB | 346 or 347 ms | 12.1, 12.4, 12.0 and 12.1, 11.7, 11.6 ms | none |

Out of the cache: with the daemon stopped, `kernel.sqlite` is replaced by a clone of itself (`cp -p --reflink=always` and a rename; `fincore` shows 0 pages in core before the start, 88,281 before a warm one). A whole root copied by `cp -a` (`runs/cold-c1`) is cold too, but its start checks the copied payload for 3.8 s and the store opens meanwhile: there the first `complete` came 184 to 196 ms (A holds its records), 261 to 273 ms (A deleted) and 12.0 to 12.4 ms (B's own root) behind the start.

**Table 7: the rows of the Kernel store** (`rig/rows.sh`, the sqlite3 shell on the stopped file, opened `mode=ro&immutable=1`).

| table | B alone (its own root, x2) | shared root behind A's delete (x2) | more |
| --- | --- | --- | --- |
| `change_event` | 1,610 | 141,611 | 140,001 |
| `operation_receipts` | 1,005 | 61,446 | 60,441 |
| `object_registry` | 1,005 | 51,006 | 50,001 |
| `admission_decisions` | 601 | 30,601 | 30,000 |
| `observations` | 400 | 20,400 | 20,000 |
| `evidence_meta` | 400 | 20,400 | 20,000 |
| `commit_log` | 209 | 10,817 | 10,608 |
| `decisions` | 201 | 10,201 | 10,000 |
| pages (free) | 1,835 (352) | 88,284 (10,063) | |
| bytes | 7,516,160 | 361,611,264 | 354,095,104 |

**Table 8: a version 2 `reach`** (`rig/reach.sh r1`: B's Bind with `"sources":["memory","nb"]` and `"operations":["find","read","reach"]`, then `{"reach":{...,"sources":[{"source":"nb","workspace":"ws-a"}]}}`, then a Find over both sources for a term of one of A's records).

| layout | `reach` | the Find's sources | results |
| --- | --- | --- | --- |
| shared | `{"request_id":"h-1","outcome":"reached"}` | `memory` `complete`, `nb` `complete` | 1, from `nb` |
| each (asked of B's root) | `{"request_id":"h-1","outcome":"reached"}` | `memory` `complete`, `nb` `complete` | 0 |

**The bet's expectations against the runs.** For the shared root: the neighbour's files change with each act (found: every act but the refused export); its version 2 Find slows with the other workspace's size (found: 4.6 to 4.8 ms against 0.85); the delete returns no byte (found: the file grows by 85 MB); the delete leaves the marker in the files (not found: 0 occurrences; the text goes and the rows stay). With a root each: the neighbour's files byte-equal across every act (found, six walks), its Find flat (found), the delete returns every byte and leaves no marker (found), a copy carries what the export leaves out (found only for the bound of 8,192 revisions; my fixture held none of the kinds of memory that an export leaves out, so for those it is unshown). The price (found, and larger than I wrote: beside a daemon's memory and start, a copy of the payload for each root, and `reach`). The two refutations that the bet named did not come: the neighbour did not move, and 64 roots ran.

**Table 9: B's Finds while A acts** (`rig/during.sh <layout> d1 10000`, and `d2`: two open loops ask B's questions the whole time, 20 Finds a second each, one as `sam` under version 1 and one as `pat` under version 2, each Find timed from the moment it was due (`rig/askloop.ts`); shared on cores 0 to 23, each on cores 24 to 47, at the same time. Figures are `d1 / d2`, in ms; "over 10" is the count of Finds that took more than 10 ms. Every Find of every window answered `complete` with its one result.)

| window | layout | seconds | v1: median | v1: 99th | v1: longest | v1: over 10 | v2: median | v2: 99th | v2: longest | v2: over 10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| idle, B alone (20 s) | shared | 20 / 20 | 1.30 / 1.34 | 1.85 / 1.89 | 1.95 / 2.06 | 0 / 0 | 1.23 / 1.35 | 1.74 / 2.06 | 2.12 / 2.24 | 0 / 0 |
| | each | 20 / 20 | 1.22 / 1.25 | 1.89 / 1.89 | 1.95 / 2.08 | 0 / 0 | 1.31 / 1.19 | 1.86 / 1.81 | 1.92 / 2.14 | 0 / 0 |
| A written by eight writers | shared | 130 / 156 | 1.74 / 1.77 | 6.37 / 5.48 | 24.25 / 13.94 | 7 / 2 | 5.29 / 4.57 | 14.09 / 13.58 | 34.38 / 17.63 | 344 of 2,603 / 326 of 3,111 |
| | each | 137 / 162 | 1.29 / 1.38 | 1.93 / 2.04 | 3.12 / 3.67 | 0 / 0 | 1.37 / 1.28 | 1.94 / 1.93 | 2.69 / 2.96 | 0 / 0 |
| idle, A holds 10,000 (20 s) | shared | 20 / 20 | 1.54 / 1.52 | 7.84 / 6.77 | 8.76 / 7.91 | 0 / 0 | 5.87 / 5.87 | 14.67 / 15.36 | 16.00 / 16.11 | 23 / 35 of 400 |
| | each | 20 / 20 | 1.29 / 1.32 | 1.83 / 1.92 | 9.30 / 1.95 | 0 / 0 | 1.37 / 1.26 | 2.03 / 1.81 | 9.34 / 1.86 | 0 / 0 |
| idle, A archived (20 s) | shared | 20 / 20 | 1.43 / 1.44 | 2.24 / 4.92 | 7.55 / 7.19 | 0 / 0 | 5.72 / 5.70 | 8.18 / 8.38 | 14.51 / 13.85 | 1 / 1 |
| | each | 20 / 20 | 1.23 / 1.29 | 2.00 / 1.88 | 2.15 / 1.93 | 0 / 0 | 1.35 / 1.34 | 1.94 / 1.87 | 2.10 / 1.91 | 0 / 0 |
| A deleted | shared (`delete-memory` until `done`) | 213 / 116 | 1.76 / 1.79 | 6.02 / 6.42 | 24.18 / 16.02 | 4 / 5 | 2.71 / 2.98 | 6.94 / 7.37 | 25.11 / 16.85 | 11 / 8 |
| | each (stop and removal) | 0.9 / 1.1 | 1.29 / 1.49 | 2.41 / 1.86 | 2.41 / 1.86 | 0 / 0 | 1.37 / 1.39 | 1.75 / 1.99 | 1.75 / 1.99 | 0 / 0 |
| idle, A deleted (20 s) | shared | 20 / 20 | 1.31 / 1.35 | 1.86 / 2.07 | 3.48 / 2.90 | 0 / 0 | 1.60 / 1.73 | 2.22 / 2.37 | 3.62 / 2.77 | 0 / 0 |
| | each | 20 / 20 | 1.29 / 1.33 | 1.83 / 1.91 | 1.91 / 2.03 | 0 / 0 | 1.33 / 1.30 | 1.86 / 1.85 | 1.93 / 2.07 | 0 / 0 |

An open loop's Find costs about 0.45 ms more than one of the walks' askings, in both layouts, since it is timed from the moment it was due. In the shared root the delete took 213 s in `d1` (116 s in `d2`; 112.5 and 114.3 s in the walks). Seat h420 measured the shared root's windows before me, on a disk; what is new here is the same loop beside a root each.

**Table 10: K Kernel stores open in one process** (`probe/multi_open.rs`, an example built against the `kernel` crate and kept out of the product's tree: `KernelStore::open` on K copies of the `eidnara/context/kernel` directory of a stopped root, one read of the log's tip and of every registry row behind each open, then eight more rounds of that read; the figures are the process behind the last round, from `/proc/self/status`; two runs, `run1 / run2` where they differ).

| store | K | resident | of it anonymous | of it mapped files | threads | descriptors | an open, median (least to longest, run1) | a later read of one store |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| none | 0 | 2.9 MB | 0.19 MB | 2.7 MB | 1 | 4 | | |
| B's: 201 memories, 7.5 MB, 1,005 registry rows | 1 | 15.6 / 15.7 MB | 3.4 MB | 12.2 / 12.4 MB | 1 | 17 | 35.0 / 24.3 ms (the process's first) | 0.68 / 0.69 ms |
| | 4 | 39.5 / 39.6 MB | 4.9 MB | 34.6 / 34.7 MB | 1 | 56 | 17.4 ms (16.0 to 24.4) | 0.70 / 0.72 ms |
| | 16 | 139.5 / 139.6 MB | 15.6 / 15.7 MB | 123.8 / 124.0 MB | 1 | 212 | 17.0 ms (15.9 to 138.0) | 0.73 ms |
| | 64 | 539.4 / 539.3 MB | 58.4 / 58.3 MB | 481.0 MB | 1 | 836 | 16.7 ms (15.3 to 111.2) | 0.83 / 0.84 ms |
| A's: 10,000 memories, 274.9 MB, 50,003 registry rows | 1 | 298.3 / 298.4 MB | 3.9 MB | 294.4 / 294.5 MB | 1 | 17 | 432.7 / 321.4 ms | 60.3 / 60.1 ms |
| | 4 | 1,169.9 / 1,169.8 MB | 6.4 / 6.3 MB | 1,163.5 / 1,163.4 MB | 1 | 56 | 324 to 376 / 289 to 316 ms | 61.8 / 62.0 ms |

An open store costs the process 0.9 MB of memory of its own at B's size ((58.4 - 0.2) / 64) and 1.6 MB at A's ((6.4 - 0.2) / 4), 13 descriptors and no thread; the rest of what is resident is the store's file, mapped, which is the file's pages and no second copy of them. An open takes 17 ms for 7.5 MB and 0.29 to 0.43 s for 275 MB: it checks every page. Against a daemon each (Table 5: 142 MB resident, of which 107 MB anonymous by `Pss_Anon`, 8 threads, 210 descriptors, 0.35 s a later start), 64 open stores of B's size hold 58 MB of their own where 64 daemons hold 6.84 GB. This is the Kernel store's share alone of one daemon over several stores: no writer, no Memory Store, no consumer of the log and no gateway are in it.
