# The frame test (outside seat h287, campaign eid-1)

One workspace, A, is walked through its life on a data root that it shares with a look-alike neighbour, B, which is
never called. Behind each operation everything that is B's is dumped and compared with what it was: every row of both
stores, every file, every page and cell of the SQLite files below the row, and fifty questions on each road with the
time of each. The rule is the frame rule of program logic: an operation on A is right only if everything outside A's
footprint is exactly as it was.

Nothing here is part of the product and no gate runs it. It stands on this branch as the evidence of the seat's bet.
The tools descend from the twin test of seat h265 (`outside/h265-twin/` on `eid-outside/eid-1/outside-h265-fields`):
`env.sh`, `mkws.sh`, `seed.sh`, `day.sh`, `census.sh`, `stage-payload.ts`, `piday-extract.ts`, `ocday.ts`, `wire.ts`,
`tokens.ts`, `compare.ts`, `objects.sh` are h265's, renamed and changed where this test needed it. New here: the
archive, restore, transfer and bulk steps and the driver (`walk.sh`), the census below the row (`phys.ts`,
`physcmp.ts`), the files' inodes and times (`filecmp.ts`), the fifty questions with their times (`ask.ts`,
`asksnap.sh`, `times.ts`), the wait behind a start (`startprobe.sh`), and the tables (`analyze.sh`, `tables.sh`,
`mdtable.sh`).

## What is here

| File | What it does |
| --- | --- |
| `env.sh` | sourced by every script; `H287_SCR` names a scratch directory, `H287_REPO` the checkout under test |
| `stage-payload.ts` | a payload directory with the launcher and its manifest alone |
| `mkws.sh`, `seed.sh`, `day.sh`, `fill.sh` | a project directory; the gateway's seeding road; one scripted session of Pi or OpenCode; the whole life of a workspace before the walk |
| `piday-extract.ts`, `ocday.ts` | the Pi extension in process with a scripted extractor, the installed OpenCode with the built plugin and a mock provider; both write the time of each tool call |
| `walk.sh` | walks A through named steps on one root; behind each step a stop, a copy, a start, 20 s idle, a stop and a copy |
| `snap.sh`, `census.sh` | with the daemon stopped: inode and time of every file, a copy of the root, every row of every table as text, every file's SHA-256, and a checkpointed copy of each SQLite file with its page list |
| `tokens.ts`, `owner.ts` | the names by which rows name A and B, followed from the folders and the unmapped ids; whose names a text holds |
| `compare.ts`, `filecmp.ts`, `phys.ts`, `physcmp.ts` | two snapshots compared by row, by file (content, inode, time), and below the row (pages; cells moved, changed, gone, new) |
| `analyze.sh`, `table.sh`, `tables.sh`, `show.sh`, `mdtable.sh` | one line a step; one table an order; the tables cut for reading and as Markdown |
| `ask.ts`, `asktools.ts`, `asksnap.sh`, `askall.sh`, `anscmp.sh`, `times.ts` | B's fifty questions on each road, asked of a copy of a snapshot under a daemon of its own; the ten answer files compared; the medians |
| `startprobe.sh` | how long B waits for its first complete Find behind a start of a fresh copy |
| `diffprobe.sh` | B's sixty questions under four bindings and three scan bounds, for a comparison of two builds answer by answer |
| `objects.sh` | the artifact objects of a stopped root against the evidence rows that name them |
| `fixture/` | the evidence file, the steps of the scripted sessions, the fifty queries |
| `run.md` | the commands of the run, in order |
| `results/` | the tables, the walks' logs, the times, and the run of each finding |

## What a pass leaves unestablished

A row, page, cell or file is attributed by the names it holds; what holds none is counted apart and is not proved to
belong to nobody. The answers are compared as bytes, so a road whose answers vary between two askings of one snapshot
(the ranked search with its dense lane) cannot be judged by them. Each order was walked once on one host. The times are
medians of fifty questions, three passes each, against the spread of three idle askings.
