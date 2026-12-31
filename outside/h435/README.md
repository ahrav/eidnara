# outside/h435: the runs behind an outside seat's findings on O2.6

Seat h435 (explore, fields) of the campaign eid-1, 31 December 2026, for the source's statement O2.6 ("the memory of a
workspace can be created, archived, transferred and deleted without touching another workspace"). This directory is no
part of the product. It stands on a branch of the seat's own, `eid-outside/eid-1/outside-h435-fields`, which opens no
pull request, and holds what the findings were measured with. The findings themselves are the seat's requests to the
campaign's lead; copies stand in `requests/`.

The branch holds two commits beside this directory, a prototype of two passages of `README.md`: what an older copy of
the store takes back, and how one workspace gets a data root of its own.

## The idea

The Kernel store is an append-only log, and such a log forgets by dropping a whole unit of it. The unit that Eidnara
drops whole is the data root; the unit that O2.6 gives a life is the workspace. The prototype makes the two one with
the unmodified build: a data root, and so a daemon and stores, for each workspace, chosen by `XDG_DATA_HOME` at the
start of each `eidnara-host` process. `rig/ws.sh` holds the rule and the acts.

## What was run

One host, x86_64 (AMD EPYC 9R14, 96 cores, one socket); the data roots, the scratch directory and the build tree on xfs
on one NVMe device, where `cp -a` clones extents (the message of the commit that brought this directory says tmpfs,
which was wrong: `df /data` showed a tmpfs that stands above the mount of `/data/tsw`). A release build of the default branch
at `9946d526c0`: `cargo build -p daemon --bin eidnara-host --locked --release`, `bun run --cwd packages/shm-native
build:native`, `bun scripts/build-host-payload.ts --release --out <dir>` (payload-manifest digest `b911c35f9feb...`,
launcher sha256 `9d3e88545a31...`). Paths in the scripts are those of the seat's scratch directory.

## rig

| script | what it does |
| --- | --- |
| `host.sh` | `eidnara-host` under a data root, a configuration directory and a home of the seat's own |
| `seed.ts` | writes test memories through `eidnara-host gateway --seed`, one process a statement (after seat h420's) |
| `ask.ts` | one workspace's fifty questions through one gateway: medians, and one sha256 over the answers |
| `snap.sh`, `snapdiff.sh`, `marker.sh`, `rows.sh` | the sha256 of every file of a root; what differs between two such lists; how often a marker stands in a root's bytes; the rows of each table of a stopped Kernel store |
| `lib.sh` | what the walks share: timed acts, the neighbour's seed and asking, the wait until a root's files stand still |
| `shared.sh` | the layout of today: A and B in one root, A walked through the product's commands |
| `each.sh` | the prototype's layout: A and B in a root each; the product's commands in A's root, then the acts on the root |
| `ws.sh` | the prototype: `template`, `create`, `archive`, `restore`, `transfer`, `delete`, `digest`, `list` for a workspace in a root of its own |
| `wswalk.sh` | the acts of O2.6 through `ws.sh`, with the neighbour's digest behind each |
| `cost.sh`, `cost-all.sh` | W workspaces in one root and in W roots: memory, threads, descriptors, disk, starts, Finds |
| `wscost.sh` | W workspaces through `ws.sh` with a template root: the device's used bytes where each root's payload is a clone |
| `startprobe.sh`, `first.ts`, `cold.sh`, `cold2.sh` | the neighbour's first complete Find behind a start, from files in the page cache and out of it |
| `undo.sh` | a delete taken back by an older copy of the store, in both layouts |
| `reach.sh`, `reach.ts` | a version 2 `reach` from the neighbour's binding to the other workspace, in both layouts |
| `during.sh`, `askloop.ts`, `during-analyze.ts` | the neighbour's Finds, open loop, while the other workspace is written, archived, restored and deleted |
| `idle.sh`, `idlewhat.sh` | the clock ticks of an idle daemon by what its root holds; its io counters and system calls |
| `probe-big.sh` | the probe over copies of a Kernel store of 10,000 records |

## runs

One directory a run. `shared-x1`, `shared-x2`, `each-x1`, `each-x2`: the two layouts at 10,000 records of A, twice;
`shared-s300`, `each-s300`: at 300. `wswalk-z1` (10,000), `wswalk-t1` (300) and `wswalk-t3` (300, each root's payload a
clone of a template's): the prototype's commands.
`cost-<layout>-<W>` and `cost-<layout>-<W>-r2`: the cost at W workspaces, two rounds. `undo-<layout>-u1`, `-u2`;
`reach-r1`; `during-<layout>-d1`, `-d2`; `idle-<layout>-i1`, `idlewhat-w1`; `cold-c1`, `cold2-k1`; `wscost-16`,
`wscost-64`; `probe`, `probe-big`.
`startprobe.jsonl`, `vacuumed-asks.jsonl`, `rows-*.txt`, `gateway-without-daemon.txt`, `payload-clone-tests.txt` and
`wscost-log.txt` stand beside them.

In a walk's directory: `acts.jsonl` (each command's time, exit status, output and the first of its error text),
`asks.jsonl` (the neighbour's askings by state), `asks-a.jsonl` (A's own questions at its source and at a copy),
`snaps.jsonl` and `diffs.jsonl` (the root's bytes by state, and the files that differ between two states),
`snaps/*.diff` (the paths that differ, where the list is short), `marks.jsonl` (the markers under each root),
`pages.jsonl`, `roots.jsonl`, `quiet.jsonl` (how long each wait for a still root took). The lists of every file's
sha256 and the seeds' printed keys are left out for their size.
In `during-*`: `windows.jsonl` (each window's start and end) and `table.txt` (the loops' times by window); the loops'
own logs, one line a Find, are left out for their size. In `probe`: one file a run of `multi_open`.

## probe

`probe/multi_open.rs` opens K Kernel stores in one process with the `kernel` crate's own `KernelStore::open`, reads
each, and prints the process's resident memory, threads and descriptors. It was built as an example of the `kernel`
crate and is kept out of that crate's tree: `cp outside/h435/probe/multi_open.rs crates/kernel/examples/ && cargo build
--locked --release -p kernel --example multi_open`, and the file taken out again.
