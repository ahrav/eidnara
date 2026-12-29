OUTSIDE explore: what A's life costs B in time: a neighbour of 10,000 records makes B's version 2 Find 5.4 times and its plugin search 3.1 times slower, and A's delete leaves B waiting 3.9 s behind every start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h287 (explore, system), host x86_64 (96 cores, a disk of its own), build `tip` = default branch at 205b64e83, release. One data root; B (zeta) holds 33 memories and is never called; A (acme) is created, writes 9,986 further records through the gateway's seeding road (10,000 puts by eight writers, 14 answered `store_busy`), is deleted with `workspace delete-memory`, and tries a second life. Behind each step the daemon is stopped, the root is copied, and B's fifty questions are asked of the copy under a daemon of its own (each Find three passes; a question's time is the median of its three). The idle spread is three askings of the unchanged snapshot.

```
$ walk2.sh r4 o4 idle create bulkbig delete create2          # outside/h287-frame on the branch
$ asksnap.sh <snapshot> zeta <B's folder> tenant-zeta <run>   # H287_WAIT=10 for the runs w1, w2
$ startprobe.sh <snapshot> <run>                              # one Find of B every 0.25 s behind `start`
```

| state of the root | Kernel store file | Find v1, median ms | Find v2 mapped | Find v2 unmapped id | Pi plugin search | B's first complete Find behind a start (3 runs) |
| --- | --- | --- | --- | --- | --- | --- |
| B alone, three idle askings | 3.1 MB | 0.73, 0.81, 0.75 | 0.80, 0.79, 0.77 | 0.66, 0.72, 0.71 | 87.4, 89.5, 87.6 | 0.06, 0.06, 0.06 s |
| A born (18 seeded records) | 3.4 MB | 0.80 | 0.79 | 0.65 | 89.7 | 0.06 s |
| A holds 9,986 more records | 270.4 MB | 0.77, 0.75, 0.80 | 4.40, 4.26, 4.23 | 4.23, 4.18, 4.06 | 268.8, 287.3, 285.4 | 0.36, 0.35, 0.35 s |
| A deleted (`done` twice) | 358.4 MB | 0.80, 0.83 | 1.22, 1.25 | 1.12, 1.10 | 284.4, 289.8 | 3.88, 3.88, 3.87 s |
| A deleted, one restart later | 358.4 MB | | | | | 3.88, 3.89, 3.88 s |
| A's second life tried (8 puts, see 4), restart | 358.4 MB | 0.88, 0.80 | 1.28, 1.26 | 1.10, 1.08 | 295.4, 284.2 | 3.88, 3.88, 3.87 s |

Read against the idle spread (v2: 0.77 to 0.80 ms; plugin search: 87.4 to 89.5 ms; start: 0.06 s in all three):

1. With A alive, each of B's version 2 Finds costs 4.3 ms against 0.79 ms (5.4 times), on the mapped and the unmapped binding alike; the version 1 Find of the same workspace does not move (0.75 to 0.80 ms). That is about 0.35 microseconds a neighbour's record a Find, and the small walk shows the same slope: about 440 records of neighbours (A's 370 and 68 that A copied into a third workspace) moved the v2 median from 0.77 to 0.82 ms (idle) to 0.94 ms.
2. B's plugin search (the `eidnara_search` tool of the Pi extension, which in this fixture answers "the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan") costs 269 to 287 ms against 88 ms (3.1 times): about 19 microseconds a neighbour's record a search. A's delete does not give it back: 284 to 295 ms behind the delete and behind the restarts that follow. The OpenCode plugin's search pays the same way (fifty searches, one asking a state): 152.7 and 158.1 ms for B alone, 281.0 ms beside A's records, 283.7 ms behind A's delete; its fifty answers were equal in all six askings.
3. A's delete gives the v2 Find back only in part (1.22 to 1.28 ms, 55 percent over idle).
4. Behind every start of the daemon B's Finds answer `{"source":"memory","outcome":"unavailable"}` until the Kernel store is open. That wait is 0.06 s for B alone, 0.35 s beside A's 9,986 live records, and 3.88 s once A is deleted, the same at each later start. In the ordinary asking (2 s behind the start) all 200 Finds of B on four roads were answered `unavailable` at the four snapshots behind the delete (`o4-04-delete`, `.r`, `o4-05-create2`, `.r`: 5 of 10 answer files differ from idle), and 10 of 10 files are equal again once the asking waits 10 s. A's own writer met the same wait: the 8 puts of its second life, sent right behind a start, were all answered `eidnara-host gateway: seeding outcome unknown (unavailable: store_starting); sending the statement again replays it, unless its memory was erased`, and stored nothing.
5. The delete makes the store larger: 66,015 pages (1,558 free) before, 87,512 pages (10,461 free) behind it; 270.4 MB to 358.4 MB, and no later step or restart returns a byte. In the small walk the same: 4,211 to 5,002 pages for a workspace of about 340 records.

Where the start's wait stands: `strace -f -k` on the daemon behind a start of the deleted root shows one thread reading the Kernel file in 4 KiB `pread64` calls (64,254 in two seconds) under `kernel::open::classify_open_kernel` <- `classify_existing_family` <- `KernelStore::open` (`crates/kernel/src/open.rs`), inside SQLite's `checkTreePage`, the page walk of its integrity check; `/proc/<pid>/io` reads 359 MB in about 4 s (stack: `results/f2-start-stack.txt`). I did not find why the same walk is eleven times shorter over 66,015 pages with A alive than over 87,512 pages behind the delete. The version 2 Find and the plugin search I did not trace to a statement; the routes are `kernel.read` on a route that names a principal (`crates/daemon/src/kernel_routes/read.rs`, `own_scope`) and the explicit-search page of the same file (h01's bet of 22 December named that read path as its target; I did not read its result, and the version 1 Find of today does not pay).

What I would change, smallest first: (1) let the Kernel store's open serve other workspaces' reads while it classifies, or bound the classification by what changed since the last clean stop; (2) give a workspace's delete an end at which its rows and free pages leave the file; (3) scope the version 2 read and the snapshot scan by the workspace's own index, as the version 1 read is. The idea behind all three, which the measurement suggests and which I did not prototype: one store file a workspace, so that create is a new file, delete is an unlink, an archive is a move, and no reader pays for a neighbour. Limits: one host, one size (about 10,000 records, 27 KiB of store a record), three runs of each start probe, two or three askings of each state; the probe's resolution is 0.3 s; `results/times-tip.txt` and `results/startprobe-o4-tip.tsv` on the branch hold every figure.
