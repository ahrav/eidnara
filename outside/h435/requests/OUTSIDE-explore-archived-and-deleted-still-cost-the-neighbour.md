OUTSIDE explore: an archived workspace costs its neighbour what a live one costs, and a deleted one keeps costing: beside 10,000 archived records a neighbour's version 2 Find takes 4.7 ms against 0.85, behind the delete 1.3 ms; its first answer behind each start waits 0.29 s against 0.012 s; and 341,051 rows and 354 MB of the deleted workspace stay in the store that both share, 295 MB of them past a VACUUM

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h435 (explore, fields), host x86_64 (96 cores; the data roots on xfs on one NVMe device, the files in the page cache), default branch at `9946d526c0`, release build (payload-manifest digest `b911c35f...`, launcher sha256 `9d3e8854...`). For O2.6 these are the cases in which the statement was not met in my runs: an act on A that B pays for. Seat h287 measured the first and the third line of the table below on 29 December at `205b64e83`; they stand unchanged at the tip two days later. New here: the archived state (the acts are commands now), many small neighbours in place of one large one, the rows that a delete leaves, a VACUUM as the best case of the shared file, and the same walk with a data root each (`OUTSIDE-explore-store-per-workspace`).

**The run.** One data root and one daemon. B (`ws-b`): 200 records of the workspace and one that the principal `pat` alone reads. A (`ws-a`): 10,000 records, eight writers, all through `eidnara-host gateway --seed`. Behind each act the walk waits until the root's files stand still and asks B's fifty questions through one gateway, three passes, under version 1 as `sam` and under version 2 as `pat`; a state's figure is the median over the fifty questions of each question's median. Two walks (`x1`, `x2`) on cores 0 to 23.

```
$ outside/h435/rig/shared.sh x1 10000      # and x2; records in outside/h435/runs/shared-x1, shared-x2
$ eidnara-host workspace archive --workspace ws-a --operator op1
{"state":"archived","at":"2026-12-31T12:30:30Z"}
eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it; data root: /data/tsw/tmp/h435-fFtx8a/sx1
$ eidnara-host workspace delete-memory --workspace ws-a --operator op1     # four times
{"cause":"claim_artifacts","joined":[],"state":"pending"}                  # exit 1 behind 25.0 s each
$ eidnara-host workspace delete-memory --workspace ws-a --operator op1     # the fifth
{"joined":[],"state":"done"}                                               # exit 0 behind 14.2 s (x2: 12.4 s)
$ eidnara-host workspace show --workspace ws-a
{"memories":0,"kept_for_one_person":0,"state":"open"}
```

| state of A | B's Find, version 2 as `pat`, median ms (x1 / x2) | version 1 as `sam` | `kernel.sqlite` |
| --- | --- | --- | --- |
| not yet written (three idle askings a walk) | 0.83, 0.87, 0.86 / 0.88, 0.82, 0.86 | 0.77 to 0.86 | 7.5 MB |
| 10,000 records, open | 4.80 / 4.56 | 0.86 / 0.85 | 276 MB |
| archived | 4.73 / 4.74 | 0.86 / 0.82 | 276 MB |
| restored | 4.72 / 4.57 | 0.84 / 0.83 | 276 MB |
| deleted (`done`), two askings | 1.33, 1.30 / 1.29, 1.25 | 0.86, 0.83 / 0.85, 0.80 | 361 MB |
| deleted, daemon started again | 1.28 / 1.28 | 0.83 / 0.78 | 361 MB |
| deleted, the file put through `VACUUM` (a copy; three askings) | 1.30, 1.34, 1.30 | 0.84, 0.86, 0.86 | 303 MB |

B's fifty answers were the same in every state (one sha256 over the results of all fifty: `71c3991fd2c0...`). Read against the idle spread:

1. **The archive takes nothing off the neighbour.** The README opens the archive with "To take one workspace's memory out of use and keep it, archive it", and `docs/portable-contract.md` says that it "keeps the workspace's records but serves its memory as off to every binding that reaches it". Both hold for A's own people. For B the 10,000 archived records cost each version 2 Find of `pat` 4.7 ms against 0.85 ms, as they did while A was open (4.6 to 4.8 ms): 5.5 times.
2. **It is the count of the other workspaces' records, not one large neighbour.** With 63 neighbours of 150 records each (`rig/cost.sh shared 64`, 9,450 records of others) workspace 0's Find as `pat` took 4.47, 4.46 and 4.53 ms; with 15 neighbours 1.55 to 1.62 ms, with 3 neighbours 1.00 to 1.03 ms, alone 0.83 to 0.89 ms. That is between 0.33 and 0.40 microseconds for each record of another workspace, from 450 to 10,000 records.
3. **The delete gives two thirds back and no more.** Behind `done`, with `show` at 0 memories, B pays 1.25 to 1.33 ms, half as much again as idle, in every later asking and behind a restart.
4. **The delete makes the shared file larger, and nothing makes it small again.** 276.2 MB before, 361.5 MB behind (88,249 pages, 10,077 of them free; x2: 88,284 and 10,064). The rows of A's life stand: against a store that holds B alone (`runs/rows-each-x2-b.txt`, `runs/rows-shared-x2-a-deleted.txt`, counted with the sqlite3 shell on the stopped files) the shared store behind the delete holds 10,000 more `decisions`, 140,001 more `change_event`, 60,441 more `operation_receipts`, 50,001 more `object_registry`, 30,000 more `admission_decisions`, 20,000 more `observations`, 20,000 more `evidence_meta` and 10,608 more `commit_log` rows: 341,051 rows, 354 MB, where B's own store is 7.5 MB. The text is gone: A's marker stood 60,000 times in 20,001 files before the delete and 0 times behind it, in the files, their logs and the free pages. The rows cannot go: `commit_log` has the triggers `commit_log_no_update` and `commit_log_no_delete`, and 37 references of `crates/kernel/src/schema.rs` are `ON DELETE RESTRICT`.
5. **A VACUUM is the best the shared file can do, and it gives B nothing.** On a copy of the stopped root, `sqlite3 kernel.sqlite 'VACUUM'` brought the file from 361.6 MB to 302.9 MB (73,959 pages, none free); the daemon opened it, B's answers were equal, the Find as `pat` took 1.30 to 1.34 ms. The product runs no VACUUM; I ran it to see the floor.
6. **Every start makes B wait for A's rows.** Right behind `eidnara-host start` returned, one gateway bound B and sent one Find every 25 ms (`rig/first.ts`, three starts a root): in the shared root behind A's delete the first `complete` came at 300, 299 and 286 ms (x2: 286, 288, 286 ms) behind 10 or 11 answers `{"outcome":"unavailable"}`; with the vacuumed file at 247, 248 and 246 ms; in a root that holds B alone at 12.1, 12.1 and 12.2 ms (x2: 12.8, 12.1, 12.4), the first answer. With the store's file out of the page cache (`rig/cold2.sh`: with the daemon stopped the file is replaced by a clone of itself, 0 pages in core before the start) the shared root behind the delete answered at 393, 402 and 391 ms and B's own root at 12.1, 11.7 and 11.6 ms; h287 measured 3.88 s from a cold file on its disk.

**Where it stands in the code.** The Find that pays is the one whose principal holds a record of its own: the walk `matching_decisions_within_budget` (`crates/kernel/src/admission.rs:3748` at the tip) reads one admitted scope by its own rows and two by the commit index, and a principal with a record of its own has two (seat h287's reading of 29 December; its prototype of a walk by the two scopes' rows stands in `OUTSIDE-explore-own-scope-walk-prototype` on its branch and is not in the tip). The wait behind a start is the open's check of every page of the one file, `PRAGMA quick_check(1)` in `classify_open_kernel` (`crates/kernel/src/open.rs:1638`). The rows stay because the store is a log that takes no delete (`crates/kernel/src/schema.rs`), and an archive is one commit of the daemon's own in that log that "changes no row" (`crates/daemon/src/kernel_routes/archive.rs`, the module's first lines), so neither act takes a row out of the way of a neighbour's read.

**The documents.** No sentence of the README or of `docs/portable-contract.md` was contradicted by these runs. Three leave out what the runs show: the README's "To take one workspace's memory out of use and keep it, archive it" (out of use for its own people; its rows stay in the neighbours' read); the contract's "within one data root the contract keeps workspaces apart" (in every answer, yes: fifty of fifty equal in every state; in time and in bytes, no); and "Deleting one project's memory", which names what a delete leaves of the workspace itself and not that the store which its neighbours read stays as large and gets larger.

**What I would change.** The smaller cures are h287's and stand as filed: the walk by the principal's own scope (prototyped there, 0.93 to 0.96 ms beside 9,986 records), an open that serves reads while it checks, and an end of a delete at which the rows leave the scan. None of them returns the 354 MB, since the log cannot give rows up. The cure that does is the unit: a store of its own for each workspace, so that an archive can stop it and a delete can remove it. `OUTSIDE-explore-store-per-workspace` has it prototyped with the unmodified build as a data root each, with the same walk: B's Find stays at 0.78 to 0.90 ms through A's 10,000 records, its archive and its removal; B's first answer behind a start comes at 12 ms; A's delete is a removal of 0.7 s that leaves no byte.

**Limits.** One host; xfs on one NVMe device; two walks at one size and two rounds of each count of neighbours; the same build's spread is the idle row (0.82 to 0.88 ms). The fixture holds seeded memories alone: no session, no captured message, no search index, so what a neighbour's plugin turn pays (h287: 174 ms against 48 ms for a plain Pi turn) is not measured again here. The VACUUM was made by the sqlite3 shell (3.40.0) on a copy; the product has no such step, and I did not ask whether it could have one beside its record of acknowledged commits.
