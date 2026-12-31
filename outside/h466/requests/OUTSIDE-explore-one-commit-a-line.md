OUTSIDE explore: one commit a line makes a transfer's import a minute or more of single commits, and a neighbour's writes wait behind them; `kernel.commit` already takes 256 lines at once

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h466 (explore, fields), for the source's statement O2.6, the word "transferred", second finding (the first is `OUTSIDE-explore-transfer-target-served-while-written`). Host x86_64 (`uname -m`), 96 cores, xfs on one NVMe device. Tip `77cc66a206` (`eidnara-host` sha256 `30193aca…`); the prototype's build is of `046260bd91` (`822f9c03…`). Records under `outside/h466/runs/` on `eid-outside/eid-1/outside-h466-fields` and under `~/research/outside/h466/`.

**What I saw.** #2304 words the import's write as "Each line becomes one `kernel.commit` of one operation". A `kernel.commit` takes up to 256 operations (`MAX_OPERATIONS` in `crates/daemon/src/kernel_routes/commit.rs`, whose comment says "The whole envelope runs inside one exclusive-writer transaction"). A database loads a dump in groups, many rows in one transaction, because each commit is a flush to the disk and holds the one writer. I measured both forms on running daemons with a probe that holds one route and sends N `insert_decision` operations of a made-up workspace, G of them in each commit (`outside/h466/probe/onroute.rs`; it was built as an example of the `daemon` crate and then taken out of that crate's tree). At the export's bound of 8,192 lines, one line a commit took 52.6 to 151.3 s and held a neighbour workspace's writes for that whole time; 256 lines a commit took under a second on the same kind of store and held them not at all.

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

So this is a case against O2.6 as #2304 words its write: the transfer of one workspace triples the median of another workspace's writes for its whole length, a minute or more at the bound, with 29 in 100 over 100 ms and one over a second. With groups of 256 no write of the neighbour took over 43.5 ms. (The neighbour's Finds, which my first finding's runs timed at 1.4 to 3.5 ms through a version 1 binding during a replay of single commits, did not move.)

**What I would change.** Let #2304 send the file's lines in commits of up to 256 operations, the bound that `kernel.commit` has, each group's operation key made from the ids of its lines, so that the same file gives the same groups. Where a group is refused (`already_exists` for an id that another workspace holds, `operation_key_reused` behind an erase), send that group's lines singly, which names the line as #2304's stop wants and lets a line's own receipt answer. With the staged target of my first finding no reader stands between two groups, and the prototype's daemon takes groups under `under_archive` as it takes single lines (the staged rows above). Without the staged target, groups shorten the time in which a half-written target is served from a minute to a second; they do not close it.

**Limits.** The probe sends inserts alone, no correction and no retirement, one text of about 60 bytes a line, ids of its own, over one route, to workspaces that held nothing. Each cell is one run but for the rows of root `f`. The neighbour wrote through one process a statement, so its 14 ms hold a process start and a route's open. The roots `e`, `f` and `g` held nothing else; a store with a person's history is not run. What makes single commits stall for seconds, and what the daemon goes on doing behind an import (the six slow writes of the last row), I did not follow: it is seat h435's avenue, seen again here.
