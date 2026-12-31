# outside-h420: the runs behind an outside seat's findings

Seat h420 (explore, fields) of the campaign eid-1, 31 December 2026, for the source's statement O2.6. This directory is
no part of the product. It stands on a branch of the seat's own, which opens no pull request, and holds what the
findings were measured with. The findings themselves are the seat's requests to the campaign's lead
(`OUTSIDE-explore-*.md`).

The two commits below this one are the prototypes:

1. "Prototype: an erase wakes the claim consumer that it waits for".
2. "Prototype: an erase has the collector reclaim sixteen artifacts under one hold of the writer".

## What was run

Release builds of `eidnara-host` on one x86_64 host (96 cores), data roots on xfs on one NVMe device: the default
branch at `4a6ff1b9eb` (launcher sha256 `91ff8398...`), the first prototype commit (`358b7008...`) and the second
(`7552e907...`). Each payload was built with `bun scripts/build-host-payload.ts --release --out <dir>`.

## scripts

Paths in the scripts are those of the seat's scratch directory.

| script | what it does |
| --- | --- |
| `host.sh`, `host-proto.sh`, `host-proto2.sh` | start one build's `eidnara-host` under a data root and a configuration directory of the seat's own |
| `seed.ts` | writes test memories through `eidnara-host gateway --seed`, one process a statement |
| `load.ts` | a neighbour's steady Finds, Reads or puts, open loop, each request timed from its scheduled send |
| `scenario.sh`, `analyze.ts` | one workspace walked through create, show, archive, export, restore and delete beside a neighbour under traffic; the neighbour's times by window |
| `cmp.sh`, `cmp-all.sh`, `round2.sh` | the same erases and deletes on the tip and on each prototype commit, in turn |
| `fresh.sh` | a workspace deleted right behind its creation |
| `p1.sh` | the phases of one delete, read from the store's file every 0.25 s |
| `prof.sh`, `prof2.sh` | the daemon's system calls during a delete, counted and by file |
| `e2.sh`, `e4.sh` | a delete beside a neighbour's bulk creation; a neighbour's erase beside a delete |
| `x1.sh` | archive, then delete in runs, `show` and `search status` between two runs, restore, a new memory |
| `delloop.sh` | `workspace delete-memory` until it says `done`, one line a run |
| `fsync.ts` | what one `fsync` costs on the file system of a path |

## runs

One directory a run, named as the findings name it: `s1`, `s2` (tip) and `s1q`, `s2q` (second prototype commit) for the
neighbour's table; `ct1`, `ct2` (tip), `cp1`, `cp2` (first commit), `cq1`, `cq2` (second commit) for the comparison;
`ft1`, `fq1` for the delete right behind a creation; `n500` to `n16000`, `p1`, `pp1`, `e2`, `e2c`, `e2p`, `e4`, `e5`,
`pr1`, `pr2`, `x1` for the rest. `acts.jsonl`, `cmp.jsonl`, `fresh.jsonl`, `delete.jsonl`, `erase.jsonl` and
`x1.jsonl` hold each command's time, exit status and output; `sizes.jsonl` the store's files in bytes; `find.log`,
`read.log` and `put.log` each request of the neighbour; `probe.txt` the commit log's tip, the claim consumer's
checkpoint and the count of the delete's batch commits.
