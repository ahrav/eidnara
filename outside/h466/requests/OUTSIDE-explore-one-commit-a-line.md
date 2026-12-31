OUTSIDE explore: one commit a line makes a transfer's import a minute or more of single commits, and a neighbour's writes wait behind them; by level and in groups the same file goes in 35 commits and under two seconds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h466 (explore, fields), for the source's statement O2.6, the word "transferred", second finding (the first is `OUTSIDE-explore-transfer-target-served-while-written`). Host x86_64 (`uname -m`), 96 cores, xfs on one NVMe device. Tip `77cc66a206` (`eidnara-host` sha256 `30193aca…`); the prototype's build is of `046260bd91` (`822f9c03…`). Records under `outside/h466/runs/` on `eid-outside/eid-1/outside-h466-fields` and under `~/research/outside/h466/`.

**What I saw.** #2304 words the import's write as "Each line becomes one `kernel.commit` of one operation". A `kernel.commit` takes up to 256 operations (`MAX_OPERATIONS` in `crates/daemon/src/kernel_routes/commit.rs`, whose comment says "The whole envelope runs inside one exclusive-writer transaction"). A database loads a dump in groups, many rows in one transaction, because each commit is a flush to the disk and holds the one writer. I measured both forms on running daemons with a probe that holds one route and sends N `insert_decision` operations of a made-up workspace, G of them in each commit (`outside/h466/probe/onroute.rs`; it was built as an example of the `daemon` crate and then taken out of that crate's tree). At the export's bound of 8,192 lines, one line a commit took 52.6 to 151.3 s and held a neighbour workspace's writes for that whole time; 256 lines a commit took under a second on the same kind of store. What a neighbour pays beside groups is corrected by the additions at the end of this request: the first table of it watched for 3 s alone, and with the file's own lines the answer depends on the count of commits (8,722, 814 or 35).

**The import's time, 8,192 lines over one held route.** Each row is one run; "longest" is the longest single commit.

| daemon, and what its store held | lines a commit | commits | seconds | longest, ms |
| --- | --- | --- | --- | --- |
| root `e`, tip, nothing | 1 | 8,192 | 52.63 | 330.6 |
| root `e`, the run above | 16 | 512 | 4.137 | 143.3 |
| root `e`, the two above | 256 | 32 | 4.911 | 849.2 |
| root `e`, the three above | 1 | 8,192 | 111.432 | 1,510.6 |
| root `e`, the four above | 16 | 512 | 13.477 | 1,876.5 |
| root `e`, the five above | 256 | 32 | 10.255 | 1,927.1 |
| root `g`, tip, a neighbour's 350 records | 256 | 32 | 0.823 | 37.4 |
| root `g`, the run above | 1 | 8,192 | 83.823 | 773.8 |
| root `f`, prototype, nothing | 256 | 32 | 0.744 | 31.8 |
| root `f`, staged under an archive | 256 | 32 | 0.810 | 33.4 |
| root `f`, open | 256 | 32 | 0.808 | 34.4 |
| root `f`, staged | 256 | 32 | 0.818 | 34.9 |
| root `f`, open, behind the four above | 1 | 8,192 | 151.282 | 3,339.3 |
| root `f`, staged, behind the five above | 1 | 8,192 | 77.399 | 1,439.6 |
| root `d`, prototype, a bound's replay of 8,722 single commits; staged | 1 | 8,192 | 114.41 | 1,145.0 |
| root `d`, the run above; staged | 256 | 32 | 0.881 | 43.3 |

One line a commit: 52.6 to 151.3 s in six runs on four daemons. 256 lines a commit: 0.74 to 0.88 s in six runs on three daemons, and 4.9 and 10.3 s on root `e`, which had just taken some 8,700 and then 17,400 commits of open workspaces. The single-line runs differ among themselves by a factor of three and hold single commits of 0.3 to 3.3 s. I did not find what moves them; seat h435's lines on the write rate that falls as a store grows and on the idle daemon's work point at the same place. Staged and open do not differ where I ran them in turn (0.744 and 0.808 s open against 0.810 and 0.818 s staged).

**Where the time goes: the system calls of the daemon** (`strace -f -c -e trace=fsync,fdatasync,pwrite64` on the seat's own daemon of root `g`, for 1,024 lines; strace slows the daemon, so the counts are the result and the seconds are not):

| 1,024 lines | commits | `fsync` calls | `pwrite64` calls |
| --- | --- | --- | --- |
| one line a commit | 1,024 | 2,318 | 221,170 |
| 256 lines a commit | 4 | 9 | 5,982 |

**What the neighbour pays** (root `g`, tip; `rig/nbw.ts`: a neighbour workspace sends one seeding `put` every 100 ms through `eidnara-host gateway --seed`, each timed from the start of its process to its printed pair; `runs/nbw-runs.log`, `runs/nbw/*.json`):

| the neighbour's writes | statements | median, ms | 95th in 100, ms | longest, ms | over 100 ms |
| --- | --- | --- | --- | --- | --- |
| alone, 30 s | 300 | 14.2 | 20.4 | 37.0 | 0 |
| beside the import at 256 lines a commit (0.82 s of import, 3 s of writes) | 30 | 14.6 | 43.3 | 43.5 | 0 |
| beside the import at one line a commit (83.8 s) | 510 | 43.3 | 396.7 | 1,247.2 | 148 |
| alone again, 30 s | 295 | 14.8 | 25.8 | 520.6 | 6 |

So this is a case against O2.6 as #2304 words its write: the transfer of one workspace triples the median of another workspace's writes for its whole length, a minute or more at the bound, with 29 in 100 over 100 ms and one over a second. With groups of 256 no write of the neighbour took over 43.5 ms in the 3 s that this run watched; the addition of 19:52 UTC corrects this row. (The neighbour's Finds, which my first finding's runs timed at 1.4 to 3.5 ms through a version 1 binding during a replay of single commits, did not move.)

**What I would change.** Let #2304 send the file's lines in commits of up to 256 operations, the bound that `kernel.commit` has, each group's operation key made from the ids of its lines, so that the same file gives the same groups. Where a group is refused (`already_exists` for an id that another workspace holds, `operation_key_reused` behind an erase), send that group's lines singly, which names the line as #2304's stop wants and lets a line's own receipt answer. With the staged target of my first finding no reader stands between two groups, and the prototype's daemon takes groups under `under_archive` as it takes single lines (the staged rows above). Without the staged target, groups in the file's order shorten the time in which a half-written target is served from 80 to 90 s to some 13 s (814 commits for the bound's file, as the additions below run it); they do not close it.

**Limits.** The probe sends inserts alone, no correction and no retirement, one text of about 60 bytes a line, ids of its own, over one route, to workspaces that held nothing. Each cell is one run but for the rows of root `f`. The neighbour wrote through one process a statement, so its 14 ms hold a process start and a route's open. The roots `e`, `f` and `g` held nothing else; a store with a person's history is not run. What makes single commits stall for seconds, and what the daemon goes on doing behind an import (the six slow writes of the last row), I did not follow: it is seat h435's avenue, seen again here.

**Added 19:33 UTC: the file's own lines with their keys, in groups.** A second probe (`outside/h466/probe/handover.rs`) sends an export's own lines over one held route as #2304 words the write (insert, supersede, retirement, with the line's ids and revision), at most G operations a commit. Records: `runs/keyed/`.

- A commit that holds a record's line together with the line that replaces it, or with its retirement, is refused whole: `{"kind":"invalid","reason":"already_exists"}`, nothing stored (the first runs of 63 and of 256 operations in one commit, `runs/keyed/e2.txt`). So a group has to end ahead of a step that replaces or retires a row which the same commit creates. With that rule the 40 records' 63 operations went in 13 commits, and the bound's 8,722 operations in 814 (808 of its heads are retired, and a retirement stands right behind its head's line).
- The bound's file, with its keys: on the tip, one commit a line into an open target, 8,722 commits in 80.46 s (root `h`, whose store held 23 lines); on the prototype, staged, at most 256 operations a commit, 814 commits in 14.17 s (root `i`, 56 lines) and in 28.30 s on root `d`, whose store held some 17,000 commits of earlier runs (`keyed-bound.log`, `e2b.txt`). Each once.
- What groups cost: the order. With one commit a line the target's export equals the source's file in every byte (`cmp` equal, on the tip and staged). With groups it holds the same 7,914 lines in another order (the export gives the rows of one commit in the order of their ids): the two files' sorted lines have one sha256 (`b9a96ba1…`), their last lines do not. So with groups the check of a hand-over is of the sorted lines, and #2304's test 1, which expects "the file's lines" from the target's export, would have to compare them as a set.
- So what I would change, said again with what the runs added: groups of up to 256 operations that end ahead of a step which replaces or retires a row of the same commit; and where the target is staged, where no reader sees an order, the first lines, then the corrections by revision, then the retirements, which for the bound's file would be about 36 commits (not run).

**Added 19:52 UTC: the neighbour beside the file's own lines, in four forms, and a correction of the table above.** `rig/phases.sh`: a neighbour workspace of 50 records sends one seeding `put` and makes one Find with its Read every 100 ms, alone for 15 s, then beside the import of the bound's file with its keys, then behind it; each form on a daemon and a store of its own (`runs/phases*.log`, `runs/phases-*/`; `rig/windows.ts` gives the windows of 15 s).

| the import of the bound's file (7,914 lines, 8,722 operations) | commits | seconds | the neighbour's writes meanwhile: median, 95th in 100, over 100 ms | behind the import |
| --- | --- | --- | --- | --- |
| tip, one commit a line, open target (root `k`) | 8,722 | 90.2 | 45.3 ms, 197.8 ms, 191 of 791 | at once as before: median 14.6 ms, 3 of 297 over 100 ms in 30 s |
| tip, at most 256 a commit in the file's order, open target (root `m`) | 814 | 13.1 | 35.3 ms, 217.6 ms, 24 of 116 | slow for 45 s more: medians 41.3, 59.6 and 58.0 ms in three windows (114 of 396 over 100 ms), then 14.6 ms |
| staged, at most 256 a commit in the file's order (roots `j` and `l`) | 814 | 12.5 and 12.5 | 45.1 and 38.4 ms, 170.2 and 199.5 ms, 24 of 117 and 29 of 112 | `workspace restore` in 18 and 28 ms; then slow for 45 s more (root `l`: medians 50.3, 58.2 and 54.0 ms, 113 of 392 over 100 ms), then 14.6 ms |
| staged, at most 256 a commit, by level: every record's first line, then the corrections by revision, then the retirements (root `o`) | 35 | 1.73 | 21.2 ms, 68.6 ms, 0 of 30 | restore in 16 ms; median 14.5 ms from the first window on; 25 of 107 over 100 ms in the first 15 s, then 6 of 597 |

Alone, ahead of each import, the neighbour's writes had a median of 12.8 to 14.3 ms and none over 100 ms (on root `k` 28.9 ms and one over: its 15 s began while another root's daemon of mine was at its work behind an import, on the same device). The neighbour's Find with its Read had a median of 2.5 to 3.0 ms alone, 3.1 to 5.2 ms beside an import and 3.7 to 7.9 ms behind one, none over 10 ms; it grows with the neighbour's own records, which its writer adds. Every one of them gave the record's own text.

What the table says:

- A neighbour's writes wait for the daemon's work behind each commit and not for the commit alone. With 8,722 commits that work runs beside the import for its 90 s; with 814 it goes on for 45 s behind an import of 13 s; with 35 there is next to none. The tip's open target and the staged one do not differ in it, and the restore adds nothing that I can see.
- A correction. The table "What the neighbour pays" above watched the neighbour for 3 s beside 32 commits of bare inserts and reads "none over 43.5 ms". A control that watched for 75 s behind the same import (root `n`) saw 23 of 120 writes over 100 ms in the first 15 s and 3 of 599 behind them. So that row holds for its 3 s alone.
- The form that leaves the neighbour nearly alone is the one by level, and it needs the staged target: its order is not the file's, which under the archive nobody is served. Its target's export equals the source's file as a set (the sorted lines of both have the sha256 `b9a96ba1…`), and behind the restore all 4,492 records that the source served were served as the source served them, none other and none missing (`runs/keyed/levels.txt`).

So the last sentence of "what I would change" is run now: staged and by level, the bound's file went in 35 commits and 1.73 s, against 8,722 commits and 80 to 90 s as #2304 words the write.

**Added 19:55 UTC: the form by level on the tip's open target, as a control.** Root `p`, tip: 35 commits in 1.67 s; the neighbour's writes had a median of 27.7 ms meanwhile, none over 100 ms; behind it a median of 14.5 ms, 24 of 111 over 100 ms in the first 15 s and 2 of 448 behind them; all 4,492 records served as the source served them at the end (`runs/phases-tip-levels.log`). So what spares the neighbour is the count of commits, with or without the staged target. What the staged target adds to this form is that its order is admissible. An open target that held every record's first line and nothing more, which is where this form stands behind its first 21 commits, served 2,670 records as the source served them, 1,822 in a wording that the source had corrected since and 808 that the source had retired (`runs/keyed/level0.txt`, on the tip).
