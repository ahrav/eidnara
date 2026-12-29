OUTSIDE explore: the frame table, part 1 of 2: what each operation on workspace A changed of its neighbour B, on the default branch's tip

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the result table of the bet, in two parts; part 2 is `OUTSIDE-explore-frame-table-2`, the archive draft and the ranked variant.

Seat h287 (explore, system), 29 December, host x86_64 (`uname -m`), 96 cores, its own disk. Two release builds, named apart in every line: `tip` = default branch at 205b64e83; `draft` = head of `eid/eid-1/2269-archive-restore` at e0b02f8f9 (base 86f0f2dba). Tools and every output: branch `eid-outside/eid-1/outside-h287-system`, directory `outside/h287-frame/` (the tools descend from h265's twin test; `run.md` there gives the commands in order).

The fixture. One data root. B (`zeta`) is laid first and is never called again: a mapped workspace `<scratch>/w/zeta/app` and an unmapped id `tenant-zeta`, 9 seeded statements each (7 puts, a correction, a retirement), two Pi sessions with typed rules that a scripted extractor turns into memories, one OpenCode session, notes, a to-do list, a session `standup`, a session `gone` that B deletes, and a session `late` whose two messages wait in the capture queue. A (`acme`) has the same folder name `app`, byte-equal statements and evidence (the artifact store holds 57 objects behind B and still 57 behind A's birth: one stored artifact for both), and the same ids for `standup`, `late`, `gone` and the OpenCode title.

The reader. Behind each operation the daemon is stopped; `snap.sh` copies the root and dumps every row of every table of both stores as text, every file with its SHA-256, inode and modification time, and every SQLite file below the row (each page's digest; each cell of a rowid table with its rowid, page, offset and digest). `tokens.ts` follows the names of A and B through all rows; a row, page, cell or file is B's where it holds a name of B alone, "both" where it holds names of both, "shared name" where it holds only a name both hold (a session id, the digest of equal text), "no name" where it holds none (the daemon's own bookkeeping). The asker (`asksnap.sh`) copies the snapshot, starts a daemon on the copy and asks B fifty questions on each road: gateway version 1 mapped, version 2 mapped, version 2 by the unmapped id, version 2 with `--scan-bound 64` (each Find with a Read of every result, three passes), the Pi plugin's own tool (fifty `eidnara_search`, the block, the first message), and the plugin's wire (notes and status of five sessions, the first page of `kernel.read`): 10 answer files. Three askings of the unchanged baseline were equal byte for byte on both builds (10 of 10), and their times are the idle spread: Find v1 0.75 to 0.78 ms, v2 0.77 to 0.82 ms, Pi search 87.1 to 89.0 ms (tip).

How to read a line. Each step is compared with the snapshot before it, which is the step before it behind one more restart; a restart alone (the `.r` snapshots, 20 s idle) changed on every line of both builds the same things and is left out of the tables: 10 Kernel rows and 2 Memory Store rows of no name (commit log, change events, receipts, outbox, the two fences), 6 files (the log, two leases, `acknowledged-commits`, the two store files), 0 to 3 pages that hold B's names alone and 6 to 21 that hold both (18 and 0 before A exists), no cell and no row of B. Cells: moved (the same bytes at another page or offset), changed, gone, new.

### tip, order o1: create, write, 300 more records, a new principal, a copy into a third workspace, erase one record, session delete, delete, the first life's statements again

| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| (a restart alone, before A exists) b1 | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 18 / 0 / 14, of 763 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 10 of 10 | 0.790, 0.821 | 91.133 |
| o1-01-create | 7 / 0 / 0 / 106 | 0 / 0 / 0 / 2 | 0,0,0,0 | 48 / 176 / 46, of 763 | 0,0,7,0 | 0 / 0 | 0,0,0,0 | 10 of 10 | 0.742, 0.762 | 85.774 |
| o1-02-write | 0 / 0 / 0 / 91 | 0 / 0 / 2 / 679 | 0,0,0,0 | 17 / 293 / 57, of 831 | 0,0,0,0 | 15 / 25 | 13,0,0,0 | 8 of 10 | 0.734, 0.773 | 92.703 |
| o1-03-bulk | 0 / 0 / 0 / 1502 | 0 / 0 / 0 / 2 | 0,0,0,0 | 8 / 723 / 155, of 1183 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.702, 0.827 | 88.551 |
| o1-04-reach | 0 / 0 / 0 / 13 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 47 / 20, of 3605 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.707, 0.881 | 90.179 |
| o1-05-copy | 0 / 0 / 0 / 370 | 0 / 0 / 0 / 2 | 0,0,0,0 | 4 / 820 / 98, of 3609 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.791, 0.936 | 94.460 |
| o1-06-erase | 0 / 0 / 0 / 12 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 85 / 16, of 4201 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.813, 0.948 | 90.797 |
| o1-07-sessiondelete | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 18 / 8, of 4208 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.751, 0.944 | 92.197 |
| o1-08-delete | 0 / 0 / 0 / 46 | 0 / 0 / 0 / 2 | 0,0,0,0 | 2 / 380 / 72, of 4211 | 8,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.829, 0.830 | 90.114 |
| o1-09-create | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 14 / 8, of 5002 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.765, 0.870 | 94.400 |

The cells of o1 that are not zero, each looked at:

- create, 7 Kernel rows of B gone (and 7 of B's cells): the rows 525 to 531 of the `outbox` table, the retire events that B's own session delete had queued, pruned by the outbox's own horizon (`DELETE FROM outbox WHERE commit_seq<=?1`, `crates/kernel/src/outbox.rs:749`) when A's first commits moved it. A queue in transit, no memory of B; counted, not a finding.
- write, Memory Store: 2 rows under a shared name: A's new `block_identities` under the session id `gone`. From here on B's answers are 8 of 10: the two files that differ are the plugin's notes and status, one line each, for B's deleted session `gone`, which A's session of the same id took over. Finding `OUTSIDE-explore-deleted-session-id`.
- write, below the row: 13 of B's Memory Store cells moved with their bytes unchanged: 5 rows of `cache_state` to another page (4 to 252) and 8 rows of `memory_capture_jobs`, B's capture queue with its two waiting messages among them, inside page 238. delete: 8 of B's `evidence_meta` cells moved from page 758 to page 484. Both stores run `secure_delete=ON`; the text of B's waiting message stands once in the raw file at every snapshot (`grep -a -c`), so the moves left no second copy.
- pages: an operation of A rewrites pages that hold B's names, 0 to 48 that hold B's alone and 14 to 820 that hold both; before A is born 499 of the Kernel store's 763 pages hold B's names alone, behind A's writes 312. B's rows share their pages with A's in every table; that is one file for all workspaces, seen from below.
- delete: 251 files of A leave (artifact objects), none of B's and none under a shared name; the objects on disk equal the live evidence rows before and behind (378 and 378, then 127 and 127: `objects.sh`). No artifact that both held was taken from B.
- the last line: the first life's statements sent again behind the delete store nothing (0 rows of A), as the contract says of a repeated operation key.
- times: no step moves B's medians beyond the idle spread except the version 2 Find behind the copy (0.94 ms against 0.77 to 0.82), which is the slope that order o4 measures.
- no line of A's operator (`{"joined":[],"state":"done"}`, `{"cause":"claim_artifacts","joined":[],"state":"pending"}`) names anything of B; `grep -c zeta` over the walk's logs is 0 on both builds. One answer to A's session is B's: A's note call in its session `gone` repeated the call id of B's deleted session and was answered `Saved session note #5.` from the command ledger, B's deleted note's number, with no note of A stored. Finding `OUTSIDE-explore-ledger-answers-across-folders` (seat h265's replay, still standing behind #2234).

### tip, order o2 (from the snapshot behind the 300 records, a root of its own): idle, delete, erase the deleted record, the statements again, session delete, a new principal, then the whole data root moved while stopped

| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| o2-02-delete | 0 / 0 / 0 / 46 | 0 / 0 / 0 / 2 | 0,0,0,0 | 4 / 362 / 68, of 3608 | 8,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.692, 0.845 | 87.492 |
| o2-03-erase | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 15 / 8, of 4385 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.782, 0.851 | 88.112 |
| o2-04-create | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 6 / 10, of 4387 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.752, 0.770 | 90.510 |
| o2-05-sessiondelete | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 9 / 16, of 4388 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.760, 0.793 | 88.751 |
| o2-06-reach | 0 / 0 / 0 / 13 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 41 / 25, of 4390 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.650, 0.720 | 90.352 |
| o2-07-moveroot | 0 / 0 / 0 / 400 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 19 / 74, of 4393 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.707, 0.740 | 88.927 |

In o2 nothing of B changes at the row (the delete moves the same 8 cells of B as in o1): the erase of a deleted record, A's refused `session.delete` (`this session is not open on this route`), a new principal who binds A and writes there (the contract's "change of who reaches the id"), and the root moved to another path (`mv r2 r2m`, the contract's other transfer) leave 0 rows, 0 files and 0 cells of B changed, and B's answers stay at the 8 of 10 that the copied snapshot already had. The 400 rows of no name at the move are the outbox's prune again.

### tip, order o4 (a root of its own, from B alone): create, 9,986 more records by eight writers, delete, eight new statements

In o4's lines A's ten thousand records were not followed id by id, so A's rows stand under "no name", and a page that B shares with them stands under "B alone": the page columns of this order say how many pages with B's names changed (of the 2,474 at the bulk step 2,430 are new index pages), not that they were B's alone.

| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| o4-02-create | 0 / 0 / 0 / 127 | 0 / 0 / 0 / 2 | 0,0,0,0 | 51 / 172 / 47, of 763 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 10 of 10 | 0.798, 0.788 | 89.725 |
| o4-03-bulkbig | 7 / 0 / 0 / 211107 | 0 / 0 / 0 / 2 | 0,0,0,0 | 2474 / 444 / 44334, of 836 | 0,0,7,0 | 0 / 0 | 0,0,0,0 | 10 of 10 | 0.765, 4.396 | 268.825 |
| o4-04-delete | 0 / 0 / 0 / 201727 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1310 / 286 / 30178, of 66015 | 8,0,0,0 | 0 / 0 | 0,0,0,0 | 5 of 10 | 0.147, 0.215 | 290.048 |
| o4-05-create2 | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 5 / 1 / 14, of 87512 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 5 of 10 | 0.175, 0.145 | 286.671 |

o4 is the order in which B is touched in time, and where B's answers move: beside A's live records the version 2 Find of a principal with a record of its own is 5.4 times slower and every turn of B's Pi session pays (a plain turn 3.6 times, a turn with a search 3.1 times); the store grows from 270 MB to 358 MB by the delete; and behind the delete the start of a fresh copy of the root (its store file out of the page cache) answers B's Finds `unavailable` for 3.9 s against 0.35 s before the delete, so that an asking 2 s behind such a start got 5 of 10 files that differ, and one 10 s behind it 10 of 10 equal. The same root started again in place opens in 0.35 s. The 8 puts of A's second life were themselves answered `store_starting`. Finding `OUTSIDE-explore-neighbour-time` has the table of times and the stack.

What a pass leaves unestablished, for both parts: one walk of each order on one host; rows are attributed by the names they hold, so a row of B that holds no name of B would stand under "no name" (the tables give those counts, and on every line they equal a restart's own except where A wrote); the OpenCode plugin's search was asked at six snapshots of the tip only (its fifty answers were equal to idle at each: behind write, delete, the 9,986 records and their delete); the gateway's tool mode was asked at seven askings of the tip only (its fifty answers equal at each; `results/tool-mode.txt`); summaries of the History Summarizer were not in the fixture (its model is the scripted one, and no session was long enough to fold).
